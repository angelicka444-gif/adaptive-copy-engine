use crate::copy_job::copy_file_with_buffer_limit;
use crate::strategy::{
    CopyPlan, DeviceEndpoint, HostResources, PlannerLimits, StrategyPlanner, WorkloadClass,
    WorkloadSummary,
};
use std::fs::{self, Metadata};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::thread;

const MAX_DIRECTORY_DEPTH: usize = 256;
const MIN_WORKER_BUFFER_BYTES: u64 = 64 * 1024;
const MAX_WORKER_BUFFER_BYTES: usize = 8 * 1024 * 1024;

#[derive(Clone, Debug)]
struct FileTask {
    source: PathBuf,
    destination: PathBuf,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FileCopyOutcome {
    pub source: PathBuf,
    pub bytes_copied: Option<u64>,
    pub error_kind: Option<io::ErrorKind>,
    pub error: Option<String>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CopyBatchReport {
    pub plan: CopyPlan,
    pub workers_used: u32,
    pub files_copied: u64,
    pub directories_created: u64,
    pub bytes_copied: u64,
    pub cancelled: bool,
    pub outcomes: Vec<FileCopyOutcome>,
}

/// Physical source and destination devices used for this copy plan.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CopyDeviceEndpoints {
    pub source: DeviceEndpoint,
    pub destination: DeviceEndpoint,
}

/// Immutable snapshot of the real plan selected immediately before file workers start.
#[derive(Clone, Debug)]
pub struct CopyExecutionPlan {
    pub plan: CopyPlan,
    pub source_device: DeviceEndpoint,
    pub destination_device: DeviceEndpoint,
    pub file_count: u64,
    pub total_bytes: u64,
    pub logical_processors: u32,
    pub available_memory_bytes: u64,
    pub planned_workers: usize,
    pub queue_capacity: usize,
    pub per_worker_buffer_bytes: usize,
}

/// Live executor counters. Active workers are copying files now; queued tasks
/// have been submitted to the bounded producer/consumer pipeline but not started.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CopyExecutionState {
    pub active_workers: usize,
    pub planned_workers: usize,
    pub queued_tasks: usize,
    /// Finalized successful and failed tasks. Cancelled work is excluded.
    pub completed_tasks: usize,
    pub successful_tasks: usize,
    pub failed_tasks: usize,
    pub queue_capacity: usize,
}

struct ExecutionCounters<'a> {
    active: &'a AtomicUsize,
    queued: &'a AtomicUsize,
    completed: &'a AtomicUsize,
    successful: &'a AtomicUsize,
    failed: &'a AtomicUsize,
}

fn notify_execution_state<F: Fn(CopyExecutionState)>(
    observer: &F,
    counters: &ExecutionCounters<'_>,
    planned_workers: usize,
    queue_capacity: usize,
) {
    observer(CopyExecutionState {
        active_workers: counters.active.load(Ordering::Acquire),
        planned_workers,
        queued_tasks: counters.queued.load(Ordering::Acquire),
        completed_tasks: counters.completed.load(Ordering::Acquire),
        successful_tasks: counters.successful.load(Ordering::Acquire),
        failed_tasks: counters.failed.load(Ordering::Acquire),
        queue_capacity,
    });
}

/// An Interrupted I/O error is cancellation only after the caller sets the cancel flag.
fn is_cancelled_interruption(kind: io::ErrorKind, cancelled: &AtomicBool) -> bool {
    kind == io::ErrorKind::Interrupted && cancelled.load(Ordering::Acquire)
}

fn invalid_input(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message)
}

fn is_reparse_or_symlink(metadata: &Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        metadata.file_attributes() & 0x0400 != 0
    }
    #[cfg(not(windows))]
    {
        metadata.file_type().is_symlink()
    }
}

fn add_file_to_workload(
    workload: &mut WorkloadSummary,
    size: u64,
    limits: PlannerLimits,
) -> io::Result<()> {
    workload.file_count = workload
        .file_count
        .checked_add(1)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "file count overflowed"))?;
    workload.total_bytes = workload
        .total_bytes
        .checked_add(size)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "workload size overflowed"))?;
    if size <= limits.small_file_threshold_bytes {
        workload.small_file_count = workload.small_file_count.checked_add(1).ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidData, "small-file count overflowed")
        })?;
    } else if size >= limits.large_file_threshold_bytes {
        workload.large_file_count = workload.large_file_count.checked_add(1).ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidData, "large-file count overflowed")
        })?;
    }
    Ok(())
}

fn ensure_destination_directory(path: &Path, created: &mut u64) -> io::Result<()> {
    if crate::copy_job::ensure_directory_no_follow(path)? {
        *created = created.checked_add(1).ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidData, "directory count overflowed")
        })?;
    }
    Ok(())
}

struct TreeCollector<'a> {
    cancelled: &'a AtomicBool,
    limits: PlannerLimits,
    tasks: Vec<FileTask>,
    workload: WorkloadSummary,
    directories_created: u64,
}

impl TreeCollector<'_> {
    fn collect_node(&mut self, source: &Path, destination: &Path, depth: usize) -> io::Result<()> {
        if self.cancelled.load(Ordering::Acquire) {
            return Err(io::Error::new(io::ErrorKind::Interrupted, "copy cancelled"));
        }
        if depth > MAX_DIRECTORY_DEPTH {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "directory tree exceeded the maximum supported depth",
            ));
        }

        let metadata = fs::symlink_metadata(source)?;
        if is_reparse_or_symlink(&metadata) {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                format!(
                    "symbolic links and reparse points are not copied: {}",
                    source.display()
                ),
            ));
        }

        if metadata.is_file() {
            add_file_to_workload(&mut self.workload, metadata.len(), self.limits)?;
            self.tasks.push(FileTask {
                source: source.to_path_buf(),
                destination: destination.to_path_buf(),
            });
            return Ok(());
        }

        if !metadata.is_dir() {
            return Err(invalid_input("source is not a regular file or directory"));
        }

        ensure_destination_directory(destination, &mut self.directories_created)?;
        for entry in fs::read_dir(source)? {
            let entry = entry?;
            let source_child = entry.path();
            let name = entry.file_name();
            let destination_child = destination.join(name);
            self.collect_node(&source_child, &destination_child, depth + 1)?;
        }
        Ok(())
    }
}

fn host_resources() -> HostResources {
    let mut system = sysinfo::System::new();
    system.refresh_memory();
    let logical_processors = thread::available_parallelism()
        .map(|count| u32::try_from(count.get()).unwrap_or(u32::MAX))
        .unwrap_or(1);
    HostResources {
        logical_processors,
        available_memory_bytes: system.available_memory(),
    }
}

fn execution_worker_count(plan: &CopyPlan, task_count: usize) -> usize {
    if task_count == 0 || !plan.has_work {
        return 0;
    }

    let requested = if plan.workload == WorkloadClass::ManySmallFiles {
        plan.metadata_workers
    } else {
        plan.io_queue_depth
    };
    let io_limit = plan.io_queue_depth.max(1);
    let memory_limit = (plan.total_buffer_budget_bytes / MIN_WORKER_BUFFER_BYTES).max(1);
    let planned_workers = u64::from(requested.max(1))
        .min(u64::from(io_limit))
        .min(memory_limit);
    usize::try_from(planned_workers)
        .unwrap_or(usize::MAX)
        .min(task_count)
        .max(1)
}

/// Copies the selected files and directory trees through the actual StrategyPlanner plan.
///
/// The planner's I/O depth bounds both the in-flight queue and worker count. For a
/// many-small-files workload, metadata_workers is an additional worker cap. Each
/// worker receives no more than its planned share of the total buffer budget.
/// Directory discovery and directory creation finish before file data is published.
pub fn copy_paths_parallel_with_progress<F>(
    sources: &[PathBuf],
    destination_root: &Path,
    cancelled: &AtomicBool,
    progress: F,
) -> io::Result<CopyBatchReport>
where
    F: Fn(&Path, u64, u64) + Sync,
{
    copy_paths_parallel_with_observer(
        sources,
        destination_root,
        cancelled,
        progress,
        |_| {},
        |_| {},
    )
}

/// Executes the StrategyPlanner plan and publishes plan/live executor snapshots
/// to the caller. The original progress-only API remains available for CLI/tests.
pub fn copy_paths_parallel_with_observer<F, P, S>(
    sources: &[PathBuf],
    destination_root: &Path,
    cancelled: &AtomicBool,
    progress: F,
    on_plan: P,
    on_state: S,
) -> io::Result<CopyBatchReport>
where
    F: Fn(&Path, u64, u64) + Sync,
    P: Fn(&CopyExecutionPlan) + Sync,
    S: Fn(CopyExecutionState) + Sync,
{
    copy_paths_parallel_with_observer_and_devices(
        sources,
        destination_root,
        CopyDeviceEndpoints::default(),
        cancelled,
        progress,
        on_plan,
        on_state,
    )
}

/// Executes the copy planner using storage endpoints resolved by the caller.
pub fn copy_paths_parallel_with_observer_and_devices<F, P, S>(
    sources: &[PathBuf],
    destination_root: &Path,
    devices: CopyDeviceEndpoints,
    cancelled: &AtomicBool,
    progress: F,
    on_plan: P,
    on_state: S,
) -> io::Result<CopyBatchReport>
where
    F: Fn(&Path, u64, u64) + Sync,
    P: Fn(&CopyExecutionPlan) + Sync,
    S: Fn(CopyExecutionState) + Sync,
{
    if cancelled.load(Ordering::Acquire) {
        return Err(io::Error::new(io::ErrorKind::Interrupted, "copy cancelled"));
    }

    let destination_metadata = fs::symlink_metadata(destination_root)?;
    if is_reparse_or_symlink(&destination_metadata) || !destination_metadata.is_dir() {
        return Err(invalid_input(
            "destination must be an existing regular directory",
        ));
    }

    let limits = PlannerLimits::default();
    let mut collector = TreeCollector {
        cancelled,
        limits,
        tasks: Vec::new(),
        workload: WorkloadSummary::default(),
        directories_created: 0,
    };

    for source in sources {
        let Some(name) = source.file_name() else {
            return Err(invalid_input("source path must have a final name"));
        };
        collector.collect_node(source, &destination_root.join(name), 0)?;
    }

    let TreeCollector {
        tasks,
        workload,
        directories_created,
        ..
    } = collector;

    let host = host_resources();
    let plan = StrategyPlanner::build(
        &devices.source,
        &devices.destination,
        workload,
        host,
        limits,
    );
    if !plan.input_valid {
        return Err(invalid_input(
            "StrategyPlanner rejected inconsistent workload data",
        ));
    }

    let workers_used = execution_worker_count(&plan, tasks.len());
    let queue_capacity = usize::try_from(plan.io_queue_depth.max(1)).unwrap_or(1);
    let per_worker_buffer = usize::try_from(plan.buffer_bytes_per_io_slot)
        .unwrap_or(MAX_WORKER_BUFFER_BYTES)
        .clamp(1, MAX_WORKER_BUFFER_BYTES);

    on_plan(&CopyExecutionPlan {
        plan: plan.clone(),
        source_device: devices.source.clone(),
        destination_device: devices.destination.clone(),
        file_count: workload.file_count,
        total_bytes: workload.total_bytes,
        logical_processors: host.logical_processors,
        available_memory_bytes: host.available_memory_bytes,
        planned_workers: workers_used,
        queue_capacity,
        per_worker_buffer_bytes: per_worker_buffer,
    });

    let mut report = CopyBatchReport {
        plan: plan.clone(),
        workers_used: u32::try_from(workers_used).unwrap_or(u32::MAX),
        directories_created,
        ..CopyBatchReport::default()
    };
    if tasks.is_empty() {
        on_state(CopyExecutionState::default());
        return Ok(report);
    }

    let (task_sender, task_receiver) = mpsc::sync_channel::<FileTask>(queue_capacity);
    let task_receiver = Arc::new(Mutex::new(task_receiver));
    let (result_sender, result_receiver) =
        mpsc::channel::<(PathBuf, Result<u64, (io::ErrorKind, String)>)>();
    let active_workers = AtomicUsize::new(0);
    let queued_tasks = AtomicUsize::new(0);
    let completed_tasks = AtomicUsize::new(0);
    let successful_tasks = AtomicUsize::new(0);
    let failed_tasks = AtomicUsize::new(0);
    let counters = ExecutionCounters {
        active: &active_workers,
        queued: &queued_tasks,
        completed: &completed_tasks,
        successful: &successful_tasks,
        failed: &failed_tasks,
    };
    let queue_state_lock = Mutex::new(());
    notify_execution_state(&on_state, &counters, workers_used, queue_capacity);

    thread::scope(|scope| {
        for _ in 0..workers_used {
            let receiver = Arc::clone(&task_receiver);
            let result_sender = result_sender.clone();
            let progress = &progress;
            let on_state = &on_state;
            let active_workers_ref = &active_workers;
            let queued_tasks_ref = &queued_tasks;
            let completed_tasks_ref = &completed_tasks;
            let successful_tasks_ref = &successful_tasks;
            let failed_tasks_ref = &failed_tasks;
            let counters_ref = &counters;
            let queue_state_lock_ref = &queue_state_lock;

            scope.spawn(move || {
                loop {
                    let task = loop {
                        // Dequeue and update telemetry under the same short lock.
                        // try_recv is non-blocking, so producers can always acquire
                        // the lock and feed a full queue without a recv/send deadlock.
                        let received = {
                            let _state_guard = queue_state_lock_ref
                                .lock()
                                .unwrap_or_else(|poisoned| poisoned.into_inner());
                            let guard = receiver
                                .lock()
                                .unwrap_or_else(|poisoned| poisoned.into_inner());
                            match guard.try_recv() {
                                Ok(task) => {
                                    queued_tasks_ref.fetch_sub(1, Ordering::AcqRel);
                                    active_workers_ref.fetch_add(1, Ordering::AcqRel);
                                    Some(task)
                                }
                                Err(mpsc::TryRecvError::Empty) => None,
                                Err(mpsc::TryRecvError::Disconnected) => return,
                            }
                        };

                        if let Some(task) = received {
                            break task;
                        }
                        thread::sleep(std::time::Duration::from_millis(1));
                    };

                    notify_execution_state(on_state, counters_ref, workers_used, queue_capacity);

                    let result = if cancelled.load(Ordering::Acquire) {
                        Err((io::ErrorKind::Interrupted, "copy cancelled".to_owned()))
                    } else {
                        copy_file_with_buffer_limit(
                            &task.source,
                            &task.destination,
                            cancelled,
                            per_worker_buffer,
                            |copied, total| progress(&task.source, copied, total),
                        )
                        .map(|report| report.bytes_copied)
                        .map_err(|error| (error.kind(), error.to_string()))
                    };
                    match &result {
                        Ok(_) => {
                            successful_tasks_ref.fetch_add(1, Ordering::AcqRel);
                            completed_tasks_ref.fetch_add(1, Ordering::AcqRel);
                        }
                        Err((kind, _)) if is_cancelled_interruption(*kind, cancelled) => {
                            // A cancellation interruption has no final file outcome.
                        }
                        Err(_) => {
                            failed_tasks_ref.fetch_add(1, Ordering::AcqRel);
                            completed_tasks_ref.fetch_add(1, Ordering::AcqRel);
                        }
                    }
                    let _ = result_sender.send((task.source, result));
                    active_workers_ref.fetch_sub(1, Ordering::AcqRel);
                    notify_execution_state(on_state, counters_ref, workers_used, queue_capacity);
                }
            });
        }

        drop(result_sender);
        'produce: for task in tasks {
            if cancelled.load(Ordering::Acquire) {
                break;
            }

            let mut pending_task = Some(task);
            loop {
                // try_send is deliberately non-blocking while the state mutex is
                // held. A blocking send here can deadlock: workers need this same
                // mutex to dequeue and update the worker counters.
                let sent = {
                    let _state_guard = queue_state_lock
                        .lock()
                        .unwrap_or_else(|poisoned| poisoned.into_inner());
                    match task_sender.try_send(
                        pending_task
                            .take()
                            .expect("pending task is restored after a full queue"),
                    ) {
                        Ok(()) => {
                            queued_tasks.fetch_add(1, Ordering::AcqRel);
                            Some(true)
                        }
                        Err(mpsc::TrySendError::Full(task)) => {
                            pending_task = Some(task);
                            Some(false)
                        }
                        Err(mpsc::TrySendError::Disconnected(_)) => None,
                    }
                };

                match sent {
                    Some(true) => {
                        notify_execution_state(&on_state, &counters, workers_used, queue_capacity);
                        break;
                    }
                    Some(false) => {
                        notify_execution_state(&on_state, &counters, workers_used, queue_capacity);
                        if cancelled.load(Ordering::Acquire) {
                            break 'produce;
                        }
                        thread::sleep(std::time::Duration::from_millis(1));
                    }
                    None => break 'produce,
                }
            }
        }
        drop(task_sender);

        while let Ok((source, result)) = result_receiver.recv() {
            match result {
                Ok(bytes) => {
                    report.files_copied = report.files_copied.saturating_add(1);
                    report.bytes_copied = report.bytes_copied.saturating_add(bytes);
                    report.outcomes.push(FileCopyOutcome {
                        source,
                        bytes_copied: Some(bytes),
                        error_kind: None,
                        error: None,
                    });
                }
                Err((kind, _message)) if is_cancelled_interruption(kind, cancelled) => {
                    report.cancelled = true;
                }
                Err((kind, message)) => {
                    report.outcomes.push(FileCopyOutcome {
                        source,
                        bytes_copied: None,
                        error_kind: Some(kind),
                        error: Some(message),
                    });
                }
            }
        }
    });

    report.cancelled |= cancelled.load(Ordering::Acquire);
    report
        .outcomes
        .sort_by(|left, right| left.source.cmp(&right.source));
    notify_execution_state(&on_state, &counters, workers_used, queue_capacity);
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::strategy::StorageKind;
    use std::fs;
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT_TEST_ID: AtomicU64 = AtomicU64::new(0);

    struct TestDir(PathBuf);

    impl TestDir {
        fn new() -> Self {
            let id = NEXT_TEST_ID.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!(
                "ace-parallel-copy-test-{}-{id}",
                std::process::id()
            ));
            fs::create_dir_all(&path).expect("create test directory");
            Self(path)
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TestDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn caller_resolved_devices_reach_the_live_plan_and_executor() {
        let temp = TestDir::new();
        let sources = (0..8)
            .map(|index| {
                let source = temp.path().join(format!("payload-{index:02}.bin"));
                fs::write(&source, vec![index as u8; 2 * 1024 * 1024]).expect("write source");
                source
            })
            .collect::<Vec<_>>();
        let destination = temp.path().join("destination");
        fs::create_dir(&destination).expect("create destination");
        let source_device = DeviceEndpoint {
            kind: StorageKind::NvmeSsd,
            physical_id: "disk:1".to_owned(),
        };
        let destination_device = DeviceEndpoint {
            kind: StorageKind::NvmeSsd,
            physical_id: "disk:2".to_owned(),
        };
        let observed = Mutex::new(None);

        let report = copy_paths_parallel_with_observer_and_devices(
            &sources,
            &destination,
            CopyDeviceEndpoints {
                source: source_device.clone(),
                destination: destination_device.clone(),
            },
            &AtomicBool::new(false),
            |_, _, _| {},
            |plan| {
                *observed.lock().expect("lock observed plan") = Some(plan.clone());
            },
            |_| {},
        )
        .expect("copy using detected endpoints");

        assert_eq!(report.files_copied, 8);
        assert_eq!(report.workers_used, 4);
        assert_eq!(report.plan.io_queue_depth, 4);
        assert_eq!(
            report.plan.strategy,
            crate::strategy::TransferStrategy::AsyncPipeline
        );
        let observed = observed
            .into_inner()
            .expect("take observed planner snapshot")
            .expect("live planner snapshot");
        assert_eq!(observed.source_device, source_device);
        assert_eq!(observed.destination_device, destination_device);
        assert_eq!(observed.file_count, 8);
        assert_eq!(observed.planned_workers, 4);
        assert_eq!(
            observed.plan.topology,
            crate::strategy::DeviceTopology::SeparatePhysicalDevices
        );
    }

    #[test]
    fn strategy_plan_drives_worker_count_and_parallel_tree_copy() {
        let temp = TestDir::new();
        let source = temp.path().join("source");
        let destination = temp.path().join("destination");
        fs::create_dir_all(source.join("nested/empty")).expect("create source tree");
        fs::create_dir(&destination).expect("create destination");
        for index in 0..128 {
            fs::write(
                source.join("nested").join(format!("{index:03}.txt")),
                format!("payload-{index}"),
            )
            .expect("write source file");
        }

        let report = copy_paths_parallel_with_progress(
            std::slice::from_ref(&source),
            &destination,
            &AtomicBool::new(false),
            |_, _, _| {},
        )
        .expect("parallel tree copy");

        assert_eq!(report.files_copied, 128);
        assert!(report.workers_used >= 1);
        assert!(report.workers_used <= report.plan.io_queue_depth);
        assert_eq!(report.outcomes.len(), 128);
        assert!(destination.join("source/nested/empty").is_dir());
        for index in 0..128 {
            let name = format!("{index:03}.txt");
            assert_eq!(
                fs::read(source.join("nested").join(&name)).expect("read source"),
                fs::read(destination.join("source/nested").join(&name)).expect("read copied file")
            );
        }
    }

    #[test]
    fn observer_reports_plan_live_workers_and_bounded_queue_state() {
        let temp = TestDir::new();
        let source = temp.path().join("source");
        let destination = temp.path().join("destination");
        fs::create_dir_all(&source).expect("create source");
        fs::create_dir(&destination).expect("create destination");
        for index in 0..64 {
            fs::write(
                source.join(format!("{index:03}.txt")),
                vec![index as u8; 128 * 1024],
            )
            .expect("write source file");
        }

        let plans = Mutex::new(Vec::new());
        let states = Mutex::new(Vec::new());
        let report = copy_paths_parallel_with_observer(
            std::slice::from_ref(&source),
            &destination,
            &AtomicBool::new(false),
            |_, _, _| {},
            |plan| plans.lock().expect("lock plans").push(plan.clone()),
            |state| states.lock().expect("lock states").push(state),
        )
        .expect("parallel copy with observer");

        let plans = plans.into_inner().expect("take plans");
        let states = states.into_inner().expect("take states");
        assert_eq!(plans.len(), 1);
        assert_eq!(plans[0].file_count, 64);
        assert_eq!(plans[0].planned_workers, report.workers_used as usize);
        assert!(plans[0].per_worker_buffer_bytes > 0);
        assert_eq!(report.files_copied, 64);
        assert!(states.iter().any(|state| state.active_workers > 0));
        assert!(
            states
                .iter()
                .all(|state| state.queued_tasks <= state.queue_capacity)
        );
        assert_eq!(states.last().map(|state| state.active_workers), Some(0));
        assert_eq!(states.last().map(|state| state.queued_tasks), Some(0));
        assert_eq!(states.last().map(|state| state.completed_tasks), Some(64));
        assert!(states.iter().any(|state| state.completed_tasks > 0));
        assert!(states.iter().any(|state| state.completed_tasks > 0));
    }

    #[test]
    fn batch_copy_reports_conflicts_without_overwriting_existing_data() {
        let temp = TestDir::new();
        let source = temp.path().join("source.txt");
        let destination = temp.path().join("destination");
        fs::write(&source, b"new data").expect("write source");
        fs::create_dir(&destination).expect("create destination");
        fs::write(destination.join("source.txt"), b"keep existing").expect("write existing target");

        let report = copy_paths_parallel_with_progress(
            std::slice::from_ref(&source),
            &destination,
            &AtomicBool::new(false),
            |_, _, _| {},
        )
        .expect("batch should report per-file conflicts");

        assert_eq!(report.files_copied, 0);
        assert_eq!(report.outcomes.len(), 1);
        assert!(report.outcomes[0].error.is_some());
        assert_eq!(
            fs::read(destination.join("source.txt")).expect("read preserved target"),
            b"keep existing"
        );
    }

    #[test]
    fn batch_copy_rejects_source_symlinks_and_pre_cancelled_jobs() {
        let temp = TestDir::new();
        let source = temp.path().join("source.txt");
        let destination = temp.path().join("destination");
        fs::write(&source, b"payload").expect("write source");
        fs::create_dir(&destination).expect("create destination");

        let cancelled = AtomicBool::new(true);
        assert_eq!(
            copy_paths_parallel_with_progress(
                std::slice::from_ref(&source),
                &destination,
                &cancelled,
                |_, _, _| {},
            )
            .expect_err("pre-cancelled batch must fail")
            .kind(),
            io::ErrorKind::Interrupted
        );

        #[cfg(unix)]
        {
            use std::os::unix::fs::symlink;
            let alias = temp.path().join("source-link.txt");
            symlink(&source, &alias).expect("create source symlink");
            assert_eq!(
                copy_paths_parallel_with_progress(
                    std::slice::from_ref(&alias),
                    &destination,
                    &AtomicBool::new(false),
                    |_, _, _| {},
                )
                .expect_err("source symlink must be rejected")
                .kind(),
                io::ErrorKind::PermissionDenied
            );
        }
    }
    #[test]
    fn failed_tasks_are_processed_outcomes_and_increment_failure_counter() {
        let temp = TestDir::new();
        let source = temp.path().join("conflict.txt");
        let destination = temp.path().join("destination");
        fs::write(&source, b"new").expect("write source");
        fs::create_dir(&destination).expect("create destination");
        fs::write(destination.join("conflict.txt"), b"keep").expect("write target");
        let final_state = Mutex::new(CopyExecutionState::default());
        let report = copy_paths_parallel_with_observer(
            std::slice::from_ref(&source),
            &destination,
            &AtomicBool::new(false),
            |_, _, _| {},
            |_| {},
            |state| *final_state.lock().expect("lock final state") = state,
        )
        .expect("conflict is a per-file result");
        assert_eq!(report.files_copied, 0);
        assert_eq!(report.outcomes.len(), 1);
        assert_eq!(
            report.outcomes[0].error_kind,
            Some(io::ErrorKind::AlreadyExists)
        );
        let state = *final_state.lock().expect("final state");
        assert_eq!(state.completed_tasks, 1);
        assert_eq!(state.successful_tasks, 0);
        assert_eq!(state.failed_tasks, 1);
    }

    #[test]
    fn cancelled_pending_tasks_do_not_advance_whole_queue_progress() {
        let temp = TestDir::new();
        let source_dir = temp.path().join("source");
        let destination = temp.path().join("destination");
        fs::create_dir(&source_dir).expect("create source");
        fs::create_dir(&destination).expect("create destination");
        let sources = (0..24)
            .map(|index| {
                let source = source_dir.join(format!("{index:02}.bin"));
                fs::write(&source, vec![index as u8; 256 * 1024]).expect("write source");
                source
            })
            .collect::<Vec<_>>();
        let cancelled = AtomicBool::new(false);
        let final_state = Mutex::new(CopyExecutionState::default());
        let report = copy_paths_parallel_with_observer(
            &sources,
            &destination,
            &cancelled,
            |_, _, _| {},
            |_| {},
            |state| {
                if state.completed_tasks > 0 {
                    cancelled.store(true, Ordering::Release);
                }
                *final_state.lock().expect("final state") = state;
            },
        )
        .expect("partial report");
        let state = *final_state.lock().expect("take state");
        assert!(report.cancelled);
        assert!(state.completed_tasks < sources.len());
        assert_eq!(
            state.completed_tasks,
            state.successful_tasks + state.failed_tasks
        );
        assert_eq!(state.completed_tasks, report.outcomes.len());
    }
    #[test]
    fn interrupted_io_is_failure_unless_cancellation_was_requested() {
        let cancelled = AtomicBool::new(false);
        assert!(!is_cancelled_interruption(
            io::ErrorKind::Interrupted,
            &cancelled
        ));
        assert!(!is_cancelled_interruption(
            io::ErrorKind::PermissionDenied,
            &cancelled
        ));
        cancelled.store(true, Ordering::Release);
        assert!(is_cancelled_interruption(
            io::ErrorKind::Interrupted,
            &cancelled
        ));
        assert!(!is_cancelled_interruption(
            io::ErrorKind::PermissionDenied,
            &cancelled
        ));
    }
}
