use std::cmp::{max, min};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum StorageKind {
    Hdd,
    SataSsd,
    NvmeSsd,
    RemovableFlash,
    Network,
    #[default]
    Unknown,
}
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum DeviceTopology {
    SamePhysicalDevice,
    SeparatePhysicalDevices,
    #[default]
    Unknown,
}
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum WorkloadClass {
    #[default]
    Empty,
    ManySmallFiles,
    LargeFileStream,
    Mixed,
}
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TransferStrategy {
    NoOp,
    SameSpindleStaged,
    SameDeviceBounded,
    IndependentReadWrite,
    AsyncPipeline,
    NetworkBounded,
    MetadataBounded,
    #[default]
    ConservativeSingleQueue,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct DeviceEndpoint {
    pub kind: StorageKind,
    pub physical_id: String,
}
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct WorkloadSummary {
    pub file_count: u64,
    pub total_bytes: u64,
    pub small_file_count: u64,
    pub large_file_count: u64,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct HostResources {
    pub logical_processors: u32,
    pub available_memory_bytes: u64,
}
impl Default for HostResources {
    fn default() -> Self {
        Self {
            logical_processors: 1,
            available_memory_bytes: 0,
        }
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PlannerLimits {
    pub max_io_queue_depth: u32,
    pub max_metadata_workers: u32,
    pub max_buffer_budget_bytes: u64,
    pub min_buffer_per_io_bytes: u64,
    pub unknown_memory_budget_bytes: u64,
    pub small_file_threshold_bytes: u64,
    pub large_file_threshold_bytes: u64,
}
impl Default for PlannerLimits {
    fn default() -> Self {
        Self {
            max_io_queue_depth: 8,
            max_metadata_workers: 4,
            max_buffer_budget_bytes: 64 * 1024 * 1024,
            min_buffer_per_io_bytes: 64 * 1024,
            unknown_memory_budget_bytes: 256 * 1024,
            small_file_threshold_bytes: 1024 * 1024,
            large_file_threshold_bytes: 128 * 1024 * 1024,
        }
    }
}
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CopyPlan {
    pub has_work: bool,
    pub input_valid: bool,
    pub conservative: bool,
    pub memory_was_unknown: bool,
    pub topology: DeviceTopology,
    pub workload: WorkloadClass,
    pub strategy: TransferStrategy,
    pub io_queue_depth: u32,
    pub metadata_workers: u32,
    pub total_buffer_budget_bytes: u64,
    pub buffer_bytes_per_io_slot: u64,
    pub rationale: Vec<String>,
}
fn topology(a: &DeviceEndpoint, b: &DeviceEndpoint) -> DeviceTopology {
    if a.physical_id.is_empty() || b.physical_id.is_empty() {
        DeviceTopology::Unknown
    } else if a.physical_id == b.physical_id {
        DeviceTopology::SamePhysicalDevice
    } else {
        DeviceTopology::SeparatePhysicalDevices
    }
}
fn classify(w: WorkloadSummary, l: PlannerLimits) -> WorkloadClass {
    if w.file_count == 0 {
        return WorkloadClass::Empty;
    }
    if w.small_file_count >= 10_000 || w.small_file_count as f64 / w.file_count as f64 >= 0.75 {
        return WorkloadClass::ManySmallFiles;
    }
    if w.large_file_count as f64 / w.file_count as f64 >= 0.25
        || w.total_bytes / w.file_count >= l.large_file_threshold_bytes
    {
        return WorkloadClass::LargeFileStream;
    }
    WorkloadClass::Mixed
}
fn buffer_budget(h: HostResources, l: PlannerLimits) -> (u64, bool) {
    let unknown = h.available_memory_bytes == 0;
    let cap = max(1, l.max_buffer_budget_bytes);
    let minimum = min(cap, max(1, l.min_buffer_per_io_bytes));
    if unknown {
        (min(cap, max(minimum, l.unknown_memory_budget_bytes)), true)
    } else {
        let sixteenth = h.available_memory_bytes / 16;
        if sixteenth < minimum {
            (min(cap, max(1, h.available_memory_bytes / 8)), false)
        } else {
            (min(cap, sixteenth), false)
        }
    }
}
pub struct StrategyPlanner;
impl StrategyPlanner {
    pub fn build(
        s: &DeviceEndpoint,
        d: &DeviceEndpoint,
        w: WorkloadSummary,
        h: HostResources,
        l: PlannerLimits,
    ) -> CopyPlan {
        let topo = topology(s, d);
        let class = classify(w, l);
        let mut p = CopyPlan {
            has_work: w.file_count != 0,
            input_valid: true,
            topology: topo,
            workload: class,
            ..CopyPlan::default()
        };
        if !p.has_work {
            p.strategy = TransferStrategy::NoOp;
            p.rationale
                .push("The source scan contains no files; no I/O workers are required.".into());
            return p;
        }
        if w.small_file_count > w.file_count
            || w.large_file_count > w.file_count
            || w.small_file_count > w.file_count.saturating_sub(w.large_file_count)
        {
            p.input_valid = false;
            p.strategy = TransferStrategy::ConservativeSingleQueue;
            p.io_queue_depth = 1;
            p.metadata_workers = 1;
            let safe = min(
                max(1, l.max_buffer_budget_bytes),
                max(1, l.min_buffer_per_io_bytes),
            );
            p.total_buffer_budget_bytes = safe;
            p.buffer_bytes_per_io_slot = safe;
            p.rationale.push(
                "File-count buckets are inconsistent; using a conservative single queue.".into(),
            );
            return p;
        }
        let network = s.kind == StorageKind::Network || d.kind == StorageKind::Network;
        let same = topo == DeviceTopology::SamePhysicalDevice;
        let separate = topo == DeviceTopology::SeparatePhysicalDevices;
        let hdd = s.kind == StorageKind::Hdd || d.kind == StorageKind::Hdd;
        let nvme = s.kind == StorageKind::NvmeSsd || d.kind == StorageKind::NvmeSsd;
        let ssd = matches!(s.kind, StorageKind::SataSsd | StorageKind::NvmeSsd)
            || matches!(d.kind, StorageKind::SataSsd | StorageKind::NvmeSsd);
        let depth;
        if network {
            p.strategy = TransferStrategy::NetworkBounded;
            depth = 2;
            p.conservative = true;
            p.rationale.push(
                "At least one endpoint is a network resource; concurrency is deliberately bounded."
                    .into(),
            );
        } else if same && hdd {
            p.strategy = TransferStrategy::SameSpindleStaged;
            depth = 1;
            p.conservative = false;
            p.rationale.push("Source and destination resolve to the same physical HDD; avoid competing seeks by staging reads and writes.".into());
        } else if same {
            p.strategy = TransferStrategy::SameDeviceBounded;
            depth = 2;
            p.conservative = false;
            p.rationale.push("Both paths resolve to the same physical device; keep a shallow queue to limit self-contention.".into());
        } else if class == WorkloadClass::ManySmallFiles {
            p.strategy = TransferStrategy::MetadataBounded;
            depth = 2;
            p.conservative = false;
            p.rationale.push("The workload is dominated by small files; metadata work is the likely bottleneck, not bulk bandwidth.".into());
        } else if separate && hdd {
            p.strategy = TransferStrategy::IndependentReadWrite;
            depth = 2;
            p.conservative = false;
            p.rationale.push("Distinct physical devices allow bounded overlap of source reads and destination writes.".into());
        } else if ssd {
            p.strategy = TransferStrategy::AsyncPipeline;
            depth = if nvme { 4 } else { 2 };
            p.conservative = !separate;
            p.rationale.push("Solid-state storage can benefit from overlapped asynchronous I/O; queue depth remains capped.".into());
        } else {
            p.strategy = TransferStrategy::ConservativeSingleQueue;
            depth = 1;
            p.conservative = true;
            p.rationale.push("Device identity or characteristics are insufficiently known; use a single bounded queue.".into());
        }
        let depth = min(
            if class == WorkloadClass::ManySmallFiles {
                min(depth, 2)
            } else {
                depth
            },
            max(1, l.max_io_queue_depth),
        );
        let (budget, unknown) = buffer_budget(h, l);
        p.memory_was_unknown = unknown;
        p.total_buffer_budget_bytes = budget;
        let slot = max(1, l.min_buffer_per_io_bytes);
        let cap = max(1, min(budget / slot, u32::MAX as u64)) as u32;
        p.io_queue_depth = max(1, min(depth, cap));
        p.buffer_bytes_per_io_slot = budget / u64::from(p.io_queue_depth);
        let cores = max(1, h.logical_processors);
        let workers = max(1, l.max_metadata_workers);
        p.metadata_workers = if class == WorkloadClass::ManySmallFiles {
            if hdd {
                1
            } else {
                min(workers, max(1, cores / 2))
            }
        } else {
            1
        };
        if class == WorkloadClass::ManySmallFiles && hdd {
            p.rationale.push("Small-file work involving an HDD is kept single-worker to avoid seek amplification.".into());
        }
        if unknown {
            p.conservative = true;
            p.rationale.push(
                "Available RAM telemetry is missing; a small fixed buffer budget is used.".into(),
            );
        }
        if topo == DeviceTopology::Unknown {
            p.conservative = true;
            p.rationale.push("Physical-device identity is unknown; no same-disk or separate-disk assumption is made.".into());
        }
        p
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn dev(k: StorageKind, id: &str) -> DeviceEndpoint {
        DeviceEndpoint {
            kind: k,
            physical_id: id.into(),
        }
    }
    fn host() -> HostResources {
        HostResources {
            logical_processors: 8,
            available_memory_bytes: 8 * 1024 * 1024 * 1024,
        }
    }
    fn small(n: u64) -> WorkloadSummary {
        WorkloadSummary {
            file_count: n,
            total_bytes: n * 16 * 1024,
            small_file_count: n,
            large_file_count: 0,
        }
    }
    #[test]
    fn empty_is_noop() {
        let p = StrategyPlanner::build(
            &dev(StorageKind::Hdd, "a"),
            &dev(StorageKind::Hdd, "b"),
            WorkloadSummary::default(),
            host(),
            PlannerLimits::default(),
        );
        assert_eq!(p.strategy, TransferStrategy::NoOp);
        assert_eq!(p.io_queue_depth, 0);
    }
    #[test]
    fn same_hdd_is_staged() {
        let p = StrategyPlanner::build(
            &dev(StorageKind::Hdd, "a"),
            &dev(StorageKind::Hdd, "a"),
            WorkloadSummary {
                file_count: 20,
                total_bytes: 2 * 1024 * 1024,
                small_file_count: 2,
                large_file_count: 0,
            },
            host(),
            PlannerLimits::default(),
        );
        assert_eq!(p.strategy, TransferStrategy::SameSpindleStaged);
        assert_eq!(p.io_queue_depth, 1);
    }
    #[test]
    fn separate_hdds_overlap() {
        let p = StrategyPlanner::build(
            &dev(StorageKind::Hdd, "a"),
            &dev(StorageKind::Hdd, "b"),
            WorkloadSummary {
                file_count: 20,
                total_bytes: 2 * 1024 * 1024,
                small_file_count: 2,
                large_file_count: 0,
            },
            host(),
            PlannerLimits::default(),
        );
        assert_eq!(p.strategy, TransferStrategy::IndependentReadWrite);
        assert_eq!(p.io_queue_depth, 2);
    }
    #[test]
    fn nvme_pipeline_is_capped() {
        let w = WorkloadSummary {
            file_count: 10,
            total_bytes: 4 * 1024 * 1024 * 1024,
            small_file_count: 0,
            large_file_count: 3,
        };
        let p = StrategyPlanner::build(
            &dev(StorageKind::NvmeSsd, "a"),
            &dev(StorageKind::NvmeSsd, "b"),
            w,
            host(),
            PlannerLimits::default(),
        );
        assert_eq!(p.strategy, TransferStrategy::AsyncPipeline);
        assert_eq!(p.io_queue_depth, 4);
    }
    #[test]
    fn same_nvme_is_shallow() {
        let w = WorkloadSummary {
            file_count: 10,
            total_bytes: 4 * 1024 * 1024 * 1024,
            small_file_count: 0,
            large_file_count: 3,
        };
        let p = StrategyPlanner::build(
            &dev(StorageKind::NvmeSsd, "a"),
            &dev(StorageKind::NvmeSsd, "a"),
            w,
            host(),
            PlannerLimits::default(),
        );
        assert_eq!(p.strategy, TransferStrategy::SameDeviceBounded);
        assert_eq!(p.io_queue_depth, 2);
    }
    #[test]
    fn small_files_choose_metadata() {
        let p = StrategyPlanner::build(
            &dev(StorageKind::SataSsd, "a"),
            &dev(StorageKind::NvmeSsd, "b"),
            small(20_000),
            host(),
            PlannerLimits::default(),
        );
        assert_eq!(p.workload, WorkloadClass::ManySmallFiles);
        assert_eq!(p.strategy, TransferStrategy::MetadataBounded);
        assert_eq!(p.metadata_workers, 4);
    }
    #[test]
    fn hdd_small_files_use_one_worker() {
        let p = StrategyPlanner::build(
            &dev(StorageKind::Hdd, "a"),
            &dev(StorageKind::SataSsd, "b"),
            small(20_000),
            host(),
            PlannerLimits::default(),
        );
        assert_eq!(p.metadata_workers, 1);
    }
    #[test]
    fn network_is_bounded() {
        let p = StrategyPlanner::build(
            &dev(StorageKind::Network, ""),
            &dev(StorageKind::NvmeSsd, "b"),
            WorkloadSummary {
                file_count: 100,
                total_bytes: 8 * 1024 * 1024,
                small_file_count: 10,
                large_file_count: 2,
            },
            host(),
            PlannerLimits::default(),
        );
        assert_eq!(p.strategy, TransferStrategy::NetworkBounded);
        assert!(p.io_queue_depth <= 2);
    }
    #[test]
    fn unknown_is_conservative() {
        let p = StrategyPlanner::build(
            &dev(StorageKind::Unknown, ""),
            &dev(StorageKind::Unknown, ""),
            WorkloadSummary {
                file_count: 100,
                total_bytes: 8 * 1024 * 1024,
                small_file_count: 10,
                large_file_count: 2,
            },
            host(),
            PlannerLimits::default(),
        );
        assert_eq!(p.strategy, TransferStrategy::ConservativeSingleQueue);
        assert_eq!(p.io_queue_depth, 1);
        assert!(p.conservative);
    }
    #[test]
    fn unknown_ram_is_bounded() {
        let p = StrategyPlanner::build(
            &dev(StorageKind::NvmeSsd, "a"),
            &dev(StorageKind::NvmeSsd, "b"),
            WorkloadSummary {
                file_count: 10,
                total_bytes: 512 * 1024 * 1024,
                small_file_count: 0,
                large_file_count: 4,
            },
            HostResources {
                logical_processors: 16,
                available_memory_bytes: 0,
            },
            PlannerLimits::default(),
        );
        assert!(p.memory_was_unknown && p.total_buffer_budget_bytes <= 256 * 1024);
    }
    #[test]
    fn inconsistent_buckets_fall_back() {
        let p = StrategyPlanner::build(
            &dev(StorageKind::SataSsd, "a"),
            &dev(StorageKind::NvmeSsd, "b"),
            WorkloadSummary {
                file_count: 10,
                total_bytes: 1000,
                small_file_count: 8,
                large_file_count: 8,
            },
            host(),
            PlannerLimits::default(),
        );
        assert!(!p.input_valid);
        assert_eq!(p.io_queue_depth, 1);
    }
    #[test]
    fn custom_caps_hold() {
        let l = PlannerLimits {
            max_io_queue_depth: 2,
            max_metadata_workers: 2,
            ..PlannerLimits::default()
        };
        let p = StrategyPlanner::build(
            &dev(StorageKind::NvmeSsd, "a"),
            &dev(StorageKind::NvmeSsd, "b"),
            small(20_000),
            host(),
            l,
        );
        assert!(p.io_queue_depth <= 2 && p.metadata_workers <= 2);
    }
    #[test]
    fn hard_cap_beats_minimum() {
        let l = PlannerLimits {
            min_buffer_per_io_bytes: 1024 * 1024,
            max_buffer_budget_bytes: 512 * 1024,
            ..PlannerLimits::default()
        };
        let p = StrategyPlanner::build(
            &dev(StorageKind::NvmeSsd, "a"),
            &dev(StorageKind::NvmeSsd, "b"),
            WorkloadSummary {
                file_count: 10,
                total_bytes: 1024 * 1024,
                small_file_count: 0,
                large_file_count: 2,
            },
            HostResources {
                logical_processors: 8,
                available_memory_bytes: 1024 * 1024,
            },
            l,
        );
        assert!(p.total_buffer_budget_bytes <= l.max_buffer_budget_bytes);
    }
}
