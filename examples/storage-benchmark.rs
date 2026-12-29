use adaptive_copy_engine::parallel_copy::{
    CopyDeviceEndpoints, CopyExecutionState, copy_paths_parallel_with_observer_and_devices,
};
use adaptive_copy_engine::strategy::{CopyPlan, DeviceEndpoint, StorageKind};
use std::error::Error;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

#[derive(Clone, Debug, Eq, PartialEq)]
struct Entry {
    path: PathBuf,
    directory: bool,
    bytes: u64,
    hash: u64,
}
fn err(s: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, s.into())
}
fn parse_kind(s: &str) -> io::Result<StorageKind> {
    match s.to_ascii_lowercase().as_str() {
        "hdd" => Ok(StorageKind::Hdd),
        "sata" | "sata-ssd" => Ok(StorageKind::SataSsd),
        "nvme" | "nvme-ssd" => Ok(StorageKind::NvmeSsd),
        "removable" => Ok(StorageKind::RemovableFlash),
        "network" => Ok(StorageKind::Network),
        "unknown" => Ok(StorageKind::Unknown),
        _ => Err(err(format!("Unknown storage kind: {s}"))),
    }
}
fn endpoint(kind: StorageKind, ids: &str) -> DeviceEndpoint {
    DeviceEndpoint {
        kind,
        physical_id: if ids == "-" {
            String::new()
        } else {
            ids.to_owned()
        },
    }
}
fn snapshot(root: &Path) -> io::Result<Vec<Entry>> {
    fn walk(root: &Path, dir: &Path, out: &mut Vec<Entry>) -> io::Result<()> {
        for item in fs::read_dir(dir)? {
            let item = item?;
            let path = item.path();
            let meta = fs::symlink_metadata(&path)?;
            if meta.file_type().is_symlink() {
                return Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    format!("symlink rejected: {}", path.display()),
                ));
            }
            let relative = path
                .strip_prefix(root)
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.to_string()))?;
            if meta.is_dir() {
                out.push(Entry {
                    path: relative.to_path_buf(),
                    directory: true,
                    bytes: 0,
                    hash: 0,
                });
                walk(root, &path, out)?;
            } else if meta.is_file() {
                let mut file = File::open(&path)?;
                let mut buf = [0u8; 128 * 1024];
                let mut bytes = 0u64;
                let mut hash = 14_695_981_039_346_656_037u64;
                loop {
                    let n = file.read(&mut buf)?;
                    if n == 0 {
                        break;
                    }
                    bytes = bytes.saturating_add(n as u64);
                    for b in &buf[..n] {
                        hash ^= u64::from(*b);
                        hash = hash.wrapping_mul(1_099_511_628_211);
                    }
                }
                out.push(Entry {
                    path: relative.to_path_buf(),
                    directory: false,
                    bytes,
                    hash,
                });
            } else {
                return Err(io::Error::new(
                    io::ErrorKind::Unsupported,
                    format!("unsupported entry: {}", path.display()),
                ));
            }
        }
        Ok(())
    }
    let mut entries = Vec::new();
    walk(root, root, &mut entries)?;
    entries.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(entries)
}
fn csv(s: &str) -> String {
    format!("\"{}\"", s.replace('"', "\"\""))
}

struct TrialResult {
    elapsed_ms: u128,
    plan: CopyPlan,
    workers: u32,
    state: CopyExecutionState,
    bytes: u64,
    files: u64,
}

fn trial(
    source: &Path,
    target: &Path,
    devices: CopyDeviceEndpoints,
) -> Result<TrialResult, Box<dyn Error>> {
    fs::create_dir(target)?;
    let final_state = std::sync::Mutex::new(CopyExecutionState::default());
    let start = Instant::now();
    let report = copy_paths_parallel_with_observer_and_devices(
        &[source.to_path_buf()],
        target,
        devices,
        &AtomicBool::new(false),
        |_, _, _| {},
        |_| {},
        |state| *final_state.lock().expect("executor mutex") = state,
    )?;
    let elapsed = start.elapsed().as_millis();
    if let Some(failed) = report.outcomes.iter().find(|o| o.error.is_some()) {
        return Err(err(format!(
            "copy failed: {}: {}",
            failed.source.display(),
            failed.error.as_deref().unwrap_or("unknown")
        ))
        .into());
    }
    if report.cancelled || report.files_copied != report.outcomes.len() as u64 {
        return Err(err("copy report is incomplete").into());
    }
    let copied = target.join(source.file_name().ok_or("source has no final component")?);
    let before = snapshot(source)?;
    let after = snapshot(&copied)?;
    if before != after {
        return Err(err("copied directory tree verification failed").into());
    }
    let files = before.iter().filter(|e| !e.directory).count() as u64;
    let state = *final_state.lock().expect("final executor state");
    Ok(TrialResult {
        elapsed_ms: elapsed,
        plan: report.plan,
        workers: report.workers_used,
        state,
        bytes: report.bytes_copied,
        files,
    })
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut a = std::env::args().skip(1);
    let source = PathBuf::from(a.next().ok_or("SOURCE_DIRECTORY required")?).canonicalize()?;
    let out = PathBuf::from(a.next().ok_or("OUTPUT_DIRECTORY required")?);
    let sk = parse_kind(&a.next().ok_or("SOURCE_KIND required")?)?;
    let si = a.next().ok_or("SOURCE_DISK_IDS required")?;
    let dk = parse_kind(&a.next().ok_or("DESTINATION_KIND required")?)?;
    let di = a.next().ok_or("DESTINATION_DISK_IDS required")?;
    let repeats = a
        .next()
        .map(|v| v.parse::<usize>())
        .transpose()?
        .unwrap_or(5);
    if a.next().is_some() || !(1..=20).contains(&repeats) {
        return Err(err("Usage: storage-benchmark SOURCE OUTPUT SOURCE_KIND SOURCE_IDS DEST_KIND DEST_IDS [REPEATS 1..20] (IDs: disk:0 or -)").into());
    }
    if !source.is_dir() {
        return Err(err("SOURCE_DIRECTORY must be an existing directory").into());
    }
    fs::create_dir_all(&out)?;
    let out = out.canonicalize()?;
    if out.starts_with(&source) {
        return Err(err("OUTPUT_DIRECTORY must be outside source tree").into());
    }

    let adaptive = CopyDeviceEndpoints {
        source: endpoint(sk, &si),
        destination: endpoint(dk, &di),
    };
    let control = CopyDeviceEndpoints {
        source: DeviceEndpoint::default(),
        destination: DeviceEndpoint::default(),
    };
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_millis();
    let root = out.join(format!("ace-benchmark-{}-{stamp}", std::process::id()));
    fs::create_dir(&root)?;
    let csv_path = root.join("results.csv");
    let mut file = OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&csv_path)?;
    writeln!(
        file,
        "repeat,mode,elapsed_ms,mib_per_second,files,bytes,strategy,queue_depth,workers,completed,successful,failed,source_kind,source_ids,destination_kind,destination_ids,verified"
    )?;

    println!(
        "Source: {}; repeats: {}; output: {}",
        source.display(),
        repeats,
        root.display()
    );
    println!(
        "Adaptive device labels must match the real paths. No cache flush or acceleration claim is performed."
    );
    for i in 0..repeats {
        let order = if i % 2 == 0 {
            [
                ("adaptive", adaptive.clone()),
                ("single-queue-control", control.clone()),
            ]
        } else {
            [
                ("single-queue-control", control.clone()),
                ("adaptive", adaptive.clone()),
            ]
        };
        for (mode, endpoints) in order {
            let target = root.join(format!("repeat-{:02}-{mode}", i + 1));
            let trial = trial(&source, &target, endpoints.clone())?;
            let rate = trial.bytes as f64
                / (1024.0 * 1024.0)
                / (trial.elapsed_ms as f64 / 1000.0).max(0.001);
            let strategy = format!("{:?}", trial.plan.strategy);
            let source_kind = format!("{:?}", endpoints.source.kind);
            let destination_kind = format!("{:?}", endpoints.destination.kind);
            let line = format!(
                "{},{},{},{:.3},{},{},{},{},{},{},{},{},{},{},{},{},true",
                i + 1,
                mode,
                trial.elapsed_ms,
                rate,
                trial.files,
                trial.bytes,
                strategy,
                trial.plan.io_queue_depth,
                trial.workers,
                trial.state.completed_tasks,
                trial.state.successful_tasks,
                trial.state.failed_tasks,
                csv(&source_kind),
                csv(&endpoints.source.physical_id),
                csv(&destination_kind),
                csv(&endpoints.destination.physical_id)
            );
            writeln!(file, "{line}")?;
            file.flush()?;
            println!(
                "repeat {} {mode}: {:.2} MiB/s · {:?} · queue {} · {} workers · verified",
                i + 1,
                rate,
                trial.plan.strategy,
                trial.plan.io_queue_depth,
                trial.workers
            );
        }
    }
    println!("CSV: {}", csv_path.display());
    println!(
        "Compare several repetitions under similar load; results apply only to this machine and these physical paths."
    );
    Ok(())
}
