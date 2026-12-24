use crate::strategy::WorkloadSummary;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

const MAX_SCAN_DEPTH: usize = 256;
#[cfg(windows)]
const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0400;

fn is_reparse_or_symlink(metadata: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
    }
    #[cfg(not(windows))]
    {
        metadata.file_type().is_symlink()
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ScanOptions {
    pub small_file_threshold_bytes: u64,
    pub large_file_threshold_bytes: u64,
    pub recursive: bool,
    pub maximum_retained_issues: usize,
}
impl Default for ScanOptions {
    fn default() -> Self {
        Self {
            small_file_threshold_bytes: 1024 * 1024,
            large_file_threshold_bytes: 128 * 1024 * 1024,
            recursive: true,
            maximum_retained_issues: 1024,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ScanIssue {
    pub path: PathBuf,
    pub operation: &'static str,
    pub kind: io::ErrorKind,
    pub message: String,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ScanResult {
    pub workload: WorkloadSummary,
    pub complete: bool,
    pub arithmetic_overflow: bool,
    pub issues: Vec<ScanIssue>,
    pub dropped_issue_count: u64,
}

struct Scanner<'a> {
    options: &'a ScanOptions,
    result: ScanResult,
}
impl Scanner<'_> {
    fn issue(&mut self, path: &Path, operation: &'static str, error: io::Error) {
        self.result.complete = false;
        if self.result.issues.len() < self.options.maximum_retained_issues {
            self.result.issues.push(ScanIssue {
                path: path.to_path_buf(),
                operation,
                kind: error.kind(),
                message: error.to_string(),
            });
        } else {
            self.result.dropped_issue_count = self.result.dropped_issue_count.saturating_add(1);
        }
    }

    fn file(&mut self, path: &Path, size: u64) {
        let w = &mut self.result.workload;
        let next_count = w.file_count.checked_add(1);
        let next_bytes = w.total_bytes.checked_add(size);
        let small = size <= self.options.small_file_threshold_bytes;
        let large = size >= self.options.large_file_threshold_bytes;
        let next_small = if small {
            w.small_file_count.checked_add(1)
        } else {
            Some(w.small_file_count)
        };
        let next_large = if large {
            w.large_file_count.checked_add(1)
        } else {
            Some(w.large_file_count)
        };
        match (next_count, next_bytes, next_small, next_large) {
            (Some(count), Some(bytes), Some(small_count), Some(large_count)) => {
                w.file_count = count;
                w.total_bytes = bytes;
                w.small_file_count = small_count;
                w.large_file_count = large_count;
            }
            _ => {
                self.result.arithmetic_overflow = true;
                self.issue(
                    path,
                    "accumulate",
                    io::Error::new(io::ErrorKind::InvalidData, "workload counters overflowed"),
                );
            }
        }
    }

    fn visit(&mut self, path: &Path, depth: usize) {
        if depth > MAX_SCAN_DEPTH {
            self.issue(
                path,
                "maximum_depth",
                io::Error::new(io::ErrorKind::InvalidData, "scan depth limit exceeded"),
            );
            return;
        }
        let metadata = match fs::symlink_metadata(path) {
            Ok(value) => value,
            Err(error) => {
                self.issue(path, "symlink_metadata", error);
                return;
            }
        };
        let kind = metadata.file_type();
        if is_reparse_or_symlink(&metadata) {
            self.issue(
                path,
                "reject_reparse_point",
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    "symbolic links and filesystem reparse points are excluded from workload scans",
                ),
            );
            return;
        }
        if kind.is_file() {
            self.file(path, metadata.len());
            return;
        }
        if !kind.is_dir() {
            return;
        }
        if depth > 0 && !self.options.recursive {
            return;
        }
        let entries = match fs::read_dir(path) {
            Ok(value) => value,
            Err(error) => {
                self.issue(path, "read_dir", error);
                return;
            }
        };
        for entry in entries {
            match entry {
                Ok(value) => self.visit(&value.path(), depth.saturating_add(1)),
                Err(error) => self.issue(path, "read_dir_entry", error),
            }
        }
    }
}

/// Counts regular files without following symbolic links or Windows reparse points.
/// Traversal is depth-bounded; filesystem failures and excluded reparse points are
/// retained as bounded diagnostics and always make the result incomplete.
pub fn scan_workload(root: impl AsRef<Path>, options: &ScanOptions) -> ScanResult {
    let root = root.as_ref();
    let mut scanner = Scanner {
        options,
        result: ScanResult {
            complete: true,
            ..ScanResult::default()
        },
    };
    if options.small_file_threshold_bytes >= options.large_file_threshold_bytes {
        scanner.issue(
            root,
            "validate_thresholds",
            io::Error::new(
                io::ErrorKind::InvalidInput,
                "small-file threshold must be less than large-file threshold",
            ),
        );
        return scanner.result;
    }
    scanner.visit(root, 0);
    scanner.result
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::{self, File};
    use std::io::Write;
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT: AtomicU64 = AtomicU64::new(0);
    struct TempDir(PathBuf);
    impl TempDir {
        fn new() -> Self {
            let path = std::env::temp_dir().join(format!(
                "ace-scanner-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir(&path).expect("create test directory");
            Self(path)
        }
    }
    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    fn write(path: &Path, bytes: usize) {
        let mut file = File::create(path).expect("create test file");
        file.write_all(&vec![b'x'; bytes]).expect("write test file");
    }

    #[test]
    fn counts_files_and_inclusive_size_buckets() {
        let temp = TempDir::new();
        fs::create_dir(temp.0.join("nested")).unwrap();
        write(&temp.0.join("empty"), 0);
        write(&temp.0.join("small"), 10);
        write(&temp.0.join("large"), 20);
        write(&temp.0.join("nested").join("child"), 5);
        let options = ScanOptions {
            small_file_threshold_bytes: 10,
            large_file_threshold_bytes: 20,
            ..ScanOptions::default()
        };
        let result = scan_workload(&temp.0, &options);
        assert!(result.complete, "{:?}", result.issues);
        assert_eq!(
            result.workload,
            WorkloadSummary {
                file_count: 4,
                total_bytes: 35,
                small_file_count: 3,
                large_file_count: 1
            }
        );
    }

    #[test]
    fn nonrecursive_scan_skips_child_directories() {
        let temp = TempDir::new();
        fs::create_dir(temp.0.join("nested")).unwrap();
        write(&temp.0.join("root"), 1);
        write(&temp.0.join("nested").join("child"), 1);
        let options = ScanOptions {
            recursive: false,
            ..ScanOptions::default()
        };
        assert_eq!(scan_workload(&temp.0, &options).workload.file_count, 1);
    }

    #[test]
    fn missing_root_is_incomplete_and_diagnostics_are_bounded() {
        let temp = TempDir::new();
        let options = ScanOptions {
            maximum_retained_issues: 0,
            ..ScanOptions::default()
        };
        let result = scan_workload(temp.0.join("missing"), &options);
        assert!(!result.complete);
        assert!(result.issues.is_empty());
        assert_eq!(result.dropped_issue_count, 1);
    }

    #[test]
    fn invalid_thresholds_fail_closed() {
        let temp = TempDir::new();
        let options = ScanOptions {
            small_file_threshold_bytes: 10,
            large_file_threshold_bytes: 10,
            ..ScanOptions::default()
        };
        let result = scan_workload(&temp.0, &options);
        assert!(!result.complete);
        assert_eq!(result.issues[0].operation, "validate_thresholds");
    }

    #[cfg(unix)]
    #[test]
    fn symlinked_directory_is_not_followed() {
        use std::os::unix::fs::symlink;
        let temp = TempDir::new();
        let outside = TempDir::new();
        write(&outside.0.join("outside"), 7);
        symlink(&outside.0, temp.0.join("link")).unwrap();
        let result = scan_workload(&temp.0, &ScanOptions::default());
        assert!(!result.complete);
        assert_eq!(result.workload.file_count, 0);
        assert_eq!(result.issues[0].operation, "reject_reparse_point");
    }

    #[cfg(windows)]
    #[test]
    fn junction_is_rejected_as_a_reparse_point() {
        use std::process::Command;

        let temp = TempDir::new();
        let target = TempDir::new();
        write(&target.0.join("must-not-be-counted"), 7);
        let junction = temp.0.join("junction");
        let output = Command::new("cmd.exe")
            .args(["/C", "mklink", "/J"])
            .arg(&junction)
            .arg(&target.0)
            .output()
            .expect("run mklink to create test junction");
        assert!(
            output.status.success(),
            "mklink /J failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );

        let result = scan_workload(&temp.0, &ScanOptions::default());
        assert!(!result.complete);
        assert_eq!(result.workload.file_count, 0);
        assert_eq!(result.issues[0].operation, "reject_reparse_point");
    }

    #[test]
    fn traversal_depth_limit_fails_closed_before_opening_child() {
        let temp = TempDir::new();
        let options = ScanOptions::default();
        let mut scanner = Scanner {
            options: &options,
            result: ScanResult {
                complete: true,
                ..ScanResult::default()
            },
        };
        scanner.visit(&temp.0.join("must-not-be-opened"), MAX_SCAN_DEPTH + 1);
        assert!(!scanner.result.complete);
        assert_eq!(scanner.result.issues[0].operation, "maximum_depth");
        assert_eq!(scanner.result.workload.file_count, 0);
    }
}
