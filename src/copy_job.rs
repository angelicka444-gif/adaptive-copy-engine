use std::ffi::{OsStr, OsString};
use std::fs::{self, File, Metadata};
use std::io::{self, Read, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use cap_fs_ext::{FollowSymlinks, OpenOptionsFollowExt, OpenOptionsMaybeDirExt};
#[cfg(windows)]
use cap_primitives::fs::OpenOptionsExt as CapOpenOptionsExt;
use cap_std::ambient_authority;
use cap_std::fs::{Dir, OpenOptions as CapOpenOptions};

const COPY_BUFFER_BYTES: usize = 8 * 1024 * 1024;
const MAX_TEMP_ATTEMPTS: u32 = 128;
static NEXT_TEMP_ID: AtomicU64 = AtomicU64::new(0);

#[cfg(test)]
thread_local! {
    static INJECTED_TEMP_WRITE_FAILURE: std::cell::Cell<Option<(usize, io::ErrorKind)>> =
        const { std::cell::Cell::new(None) };
    static LAST_COPY_BUFFER_SIZE: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CopyFileReport {
    pub source: PathBuf,
    pub destination: PathBuf,
    pub bytes_copied: u64,
}

fn invalid_input(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message)
}

/// Select a bounded streaming buffer from real available-RAM telemetry,
/// logical CPU count and current file size. Device identity remains unknown:
/// this does not pretend to know whether two paths share a physical disk.
fn buffer_size_for(file_bytes: u64, available_memory_bytes: u64, processors: u32) -> usize {
    use crate::strategy::{
        DeviceEndpoint, HostResources, PlannerLimits, StorageKind, StrategyPlanner, WorkloadSummary,
    };

    let limits = PlannerLimits::default();
    let workload = WorkloadSummary {
        file_count: 1,
        total_bytes: file_bytes,
        small_file_count: u64::from(file_bytes <= limits.small_file_threshold_bytes),
        large_file_count: u64::from(file_bytes >= limits.large_file_threshold_bytes),
    };
    let unknown_device = DeviceEndpoint {
        kind: StorageKind::Unknown,
        physical_id: String::new(),
    };
    let plan = StrategyPlanner::build(
        &unknown_device,
        &unknown_device,
        workload,
        HostResources {
            logical_processors: processors.max(1),
            available_memory_bytes,
        },
        limits,
    );

    // Tiny files do not need a large allocation; large streams scale gradually
    // and are capped at 8 MiB per active copy.
    let size_target = file_bytes
        .div_ceil(64)
        .clamp(64 * 1024, COPY_BUFFER_BYTES as u64);
    usize::try_from(plan.buffer_bytes_per_io_slot.min(size_target))
        .unwrap_or(64 * 1024)
        .clamp(64 * 1024, COPY_BUFFER_BYTES)
}

fn planned_buffer_size(file_bytes: u64) -> usize {
    let mut system = sysinfo::System::new();
    system.refresh_memory();
    let available_memory = system.available_memory();
    let processors = std::thread::available_parallelism()
        .map(|count| u32::try_from(count.get()).unwrap_or(u32::MAX))
        .unwrap_or(1);
    buffer_size_for(file_bytes, available_memory, processors)
}

fn is_reparse_or_symlink(metadata: &Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        // FILE_ATTRIBUTE_REPARSE_POINT: reject symlinks, junctions and other reparse points.
        metadata.file_attributes() & 0x0400 != 0
    }
    #[cfg(not(windows))]
    {
        metadata.file_type().is_symlink()
    }
}

/// Turn a user path into a root capability plus normalized relative components.
/// Each component is subsequently opened relative to the already-open parent
/// with symlink/reparse following disabled.
fn split_absolute_path(path: &Path) -> io::Result<(PathBuf, Vec<OsString>)> {
    let absolute = if path.is_absolute() {
        path.to_path_buf()
    } else {
        if path
            .components()
            .any(|component| matches!(component, Component::Prefix(_)))
        {
            return Err(invalid_input("drive-relative paths are not supported"));
        }
        std::env::current_dir()?.join(path)
    };

    let mut components = absolute.components();

    #[cfg(windows)]
    let root = {
        let prefix = match components.next() {
            Some(Component::Prefix(prefix)) => prefix.as_os_str(),
            _ => {
                return Err(invalid_input(
                    "absolute Windows path must include a volume or UNC share",
                ));
            }
        };
        match components.next() {
            Some(Component::RootDir) => {}
            _ => return Err(invalid_input("absolute Windows path must be rooted")),
        }
        let mut root = PathBuf::from(prefix);
        root.push("\\");
        root
    };

    #[cfg(not(windows))]
    let root = {
        match components.next() {
            Some(Component::RootDir) => {}
            _ => return Err(invalid_input("absolute path must be rooted")),
        }
        PathBuf::from("/")
    };

    let mut names: Vec<OsString> = Vec::new();
    for component in components {
        match component {
            Component::Normal(name) => names.push(name.to_os_string()),
            Component::CurDir => {}
            Component::ParentDir => {
                names.pop();
            }
            Component::Prefix(_) | Component::RootDir => {
                return Err(invalid_input("unexpected root component in absolute path"));
            }
        }
    }

    Ok((root, names))
}

fn open_absolute_dir_no_follow(path: &Path) -> io::Result<Dir> {
    let (root, names) = split_absolute_path(path)?;
    let mut directory = Dir::open_ambient_dir(&root, ambient_authority())?;
    for name in names {
        directory = open_directory_child_no_follow(&directory, &name)?;
    }
    Ok(directory)
}

/// Copy one regular file using bounded streaming I/O.
///
/// Publication uses a same-directory hard link, which atomically fails if the
/// destination name already exists. The temp file is removed on every exit path.
///
/// Source and destination parents are walked from a filesystem-root capability.
/// Each directory component and the final file name is opened relative to an
/// already-open parent with symlink/reparse following disabled. Publication is
/// performed through the opened destination directory capability.
pub fn copy_file(source: &Path, destination: &Path) -> io::Result<CopyFileReport> {
    let cancelled = AtomicBool::new(false);
    copy_file_with_progress(source, destination, &cancelled, |_, _| {})
}

/// Copy a file through opened source and destination directory capabilities.
/// The final destination name is published atomically without replacing an entry.
pub fn copy_file_with_progress<F>(
    source: &Path,
    destination: &Path,
    cancelled: &AtomicBool,
    mut progress: F,
) -> io::Result<CopyFileReport>
where
    F: FnMut(u64, u64),
{
    copy_file_with_progress_limited(source, destination, cancelled, None, &mut progress)
}

/// Copy a file while respecting the executor's per-worker memory allocation.
pub(crate) fn copy_file_with_buffer_limit<F>(
    source: &Path,
    destination: &Path,
    cancelled: &AtomicBool,
    buffer_limit_bytes: usize,
    mut progress: F,
) -> io::Result<CopyFileReport>
where
    F: FnMut(u64, u64),
{
    copy_file_with_progress_limited(
        source,
        destination,
        cancelled,
        Some(buffer_limit_bytes),
        &mut progress,
    )
}

fn copy_file_with_progress_limited<F>(
    source: &Path,
    destination: &Path,
    cancelled: &AtomicBool,
    buffer_limit_bytes: Option<usize>,
    progress: &mut F,
) -> io::Result<CopyFileReport>
where
    F: FnMut(u64, u64),
{
    let source_name = source
        .file_name()
        .ok_or_else(|| invalid_input("source must name a file"))?;
    let source_parent = source
        .parent()
        .filter(|value| !value.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let destination_name = destination
        .file_name()
        .ok_or_else(|| invalid_input("destination must name a file"))?;
    let destination_parent = destination
        .parent()
        .filter(|value| !value.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));

    let source_dir = open_absolute_dir_no_follow(source_parent)?;
    let destination_dir = open_absolute_dir_no_follow(destination_parent)?;
    let mut report = CopyDirectoryReport::default();

    let mut report_progress = |_: &Path, copied, total| progress(copied, total);
    CopyFileOperation {
        source_dir: &source_dir,
        destination_dir: &destination_dir,
        source_name,
        destination_name,
        relative_source: Path::new(source_name),
        cancelled,
        buffer_limit_bytes,
        progress: &mut report_progress,
        report: &mut report,
    }
    .run()?;

    Ok(CopyFileReport {
        source: source.to_path_buf(),
        destination: destination.to_path_buf(),
        bytes_copied: report.bytes_copied,
    })
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CopyDirectoryReport {
    pub files_copied: u64,
    pub directories_created: u64,
    pub bytes_copied: u64,
}

fn checked_next_report_counts(
    report: &CopyDirectoryReport,
    bytes_copied: u64,
) -> io::Result<(u64, u64)> {
    let files = report
        .files_copied
        .checked_add(1)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "file count overflowed"))?;
    let bytes = report
        .bytes_copied
        .checked_add(bytes_copied)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "byte count overflowed"))?;
    Ok((files, bytes))
}

struct CapabilityTempGuard<'a> {
    directory: &'a Dir,
    name: OsString,
}

impl Drop for CapabilityTempGuard<'_> {
    fn drop(&mut self) {
        let _ = self.directory.remove_file(&self.name);
    }
}

fn open_directory_child_no_follow(parent: &Dir, name: &OsStr) -> io::Result<Dir> {
    let mut options = CapOpenOptions::new();
    options
        .read(true)
        .follow(FollowSymlinks::No)
        .maybe_dir(true);

    // cap_std::fs::Dir::from_std_file requires Windows directory handles
    // to deny FILE_SHARE_DELETE; otherwise an opened ancestor can be renamed
    // while capability-relative operations still rely on its identity.
    #[cfg(windows)]
    options.share_mode(0x0000_0001 | 0x0000_0002); // FILE_SHARE_READ | FILE_SHARE_WRITE

    let file = parent.open_with(Path::new(name), &options)?.into_std();
    let metadata = file.metadata()?;
    if is_reparse_or_symlink(&metadata) {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            format!(
                "refusing to traverse a symlink or reparse point: {}",
                name.to_string_lossy()
            ),
        ));
    }
    if !metadata.is_dir() {
        return Err(invalid_input("expected a regular directory"));
    }

    // The file was opened relative to the parent directory handle with
    // FollowSymlinks::No; converting that open handle preserves object identity.
    Ok(Dir::from_std_file(file))
}

fn open_file_child_no_follow(parent: &Dir, name: &OsStr) -> io::Result<File> {
    // Check entry type without following links so directory sources receive
    // the same InvalidInput result on Windows and POSIX. The subsequent open
    // remains handle-relative with FollowSymlinks::No.
    let entry_metadata = parent.symlink_metadata(name)?;
    if !entry_metadata.is_file() {
        return Err(invalid_input("expected a regular file"));
    }

    let mut options = CapOpenOptions::new();
    options.read(true).follow(FollowSymlinks::No);

    // Keep a stable source snapshot on Windows: allow readers, deny writes/deletes.
    #[cfg(windows)]
    options.share_mode(0x0000_0001); // FILE_SHARE_READ

    let file = parent.open_with(Path::new(name), &options)?.into_std();
    let metadata = file.metadata()?;
    if is_reparse_or_symlink(&metadata) {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            format!(
                "refusing to read a symlink or reparse point: {}",
                name.to_string_lossy()
            ),
        ));
    }
    if !metadata.is_file() {
        return Err(invalid_input("expected a regular file"));
    }
    Ok(file)
}

fn open_or_create_root_directory_no_follow(path: &Path) -> io::Result<(Dir, bool)> {
    let name = path
        .file_name()
        .ok_or_else(|| invalid_input("destination directory path must have a final name"))?;
    let parent = path
        .parent()
        .filter(|value| !value.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));

    let parent_dir = open_absolute_dir_no_follow(parent)?;
    let created = match parent_dir.symlink_metadata(name) {
        Ok(_) => false,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            parent_dir.create_dir(name)?;
            true
        }
        Err(error) => return Err(error),
    };
    let directory = open_directory_child_no_follow(&parent_dir, name)?;
    Ok((directory, created))
}

pub(crate) fn ensure_directory_no_follow(path: &Path) -> io::Result<bool> {
    let (_directory, created) = open_or_create_root_directory_no_follow(path)?;
    Ok(created)
}

fn write_temp_chunk(temp_file: &mut File, bytes: &[u8]) -> io::Result<()> {
    #[cfg(test)]
    {
        let injected = INJECTED_TEMP_WRITE_FAILURE.with(std::cell::Cell::get);
        if let Some((remaining, kind)) = injected {
            if remaining <= bytes.len() {
                if remaining > 0 {
                    temp_file.write_all(&bytes[..remaining])?;
                }
                INJECTED_TEMP_WRITE_FAILURE.with(|failure| failure.set(None));
                return Err(io::Error::new(
                    kind,
                    "injected temporary-file write failure",
                ));
            }
            INJECTED_TEMP_WRITE_FAILURE.with(|failure| {
                failure.set(Some((remaining - bytes.len(), kind)));
            });
        }
    }
    temp_file.write_all(bytes)
}

fn create_capability_temp(
    destination_dir: &Dir,
    destination_name: &OsStr,
) -> io::Result<(OsString, File)> {
    for _ in 0..MAX_TEMP_ATTEMPTS {
        let id = NEXT_TEMP_ID.fetch_add(1, Ordering::Relaxed);
        let mut name = OsString::from(".");
        name.push(destination_name);
        name.push(format!(".ace-tmp-{}-{id}", std::process::id()));

        let mut options = CapOpenOptions::new();
        options
            .read(true)
            .write(true)
            .create_new(true)
            .follow(FollowSymlinks::No);
        match destination_dir.open_with(Path::new(&name), &options) {
            Ok(file) => return Ok((name, file.into_std())),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    }

    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "unable to allocate a unique temporary file beside the destination",
    ))
}

struct CopyFileOperation<'a, F> {
    source_dir: &'a Dir,
    destination_dir: &'a Dir,
    source_name: &'a OsStr,
    destination_name: &'a OsStr,
    relative_source: &'a Path,
    cancelled: &'a AtomicBool,
    buffer_limit_bytes: Option<usize>,
    progress: &'a mut F,
    report: &'a mut CopyDirectoryReport,
}

impl<F> CopyFileOperation<'_, F>
where
    F: FnMut(&Path, u64, u64),
{
    fn run(self) -> io::Result<()> {
        let Self {
            source_dir,
            destination_dir,
            source_name,
            destination_name,
            relative_source,
            cancelled,
            buffer_limit_bytes,
            progress,
            report,
        } = self;

        let mut source_file = open_file_child_no_follow(source_dir, source_name)?;
        let initial_metadata = source_file.metadata()?;
        let initial_length = initial_metadata.len();
        let initial_modified = initial_metadata.modified().ok();

        let (temp_name, mut temp_file) = create_capability_temp(destination_dir, destination_name)?;
        let _temp_guard = CapabilityTempGuard {
            directory: destination_dir,
            name: temp_name.clone(),
        };

        // Batch execution already measured host resources and divided its
        // memory budget between workers. Re-querying sysinfo and rebuilding a
        // StrategyPlanner plan for every file adds avoidable overhead to
        // many-small-files workloads. Reuse that worker budget directly.
        let buffer_size = match buffer_limit_bytes {
            Some(limit) => {
                let size_target = initial_length
                    .div_ceil(64)
                    .clamp(64 * 1024, COPY_BUFFER_BYTES as u64);
                usize::try_from(size_target)
                    .unwrap_or(64 * 1024)
                    .min(limit.max(64 * 1024))
                    .clamp(64 * 1024, COPY_BUFFER_BYTES)
            }
            None => planned_buffer_size(initial_length),
        };
        let mut buffer = vec![0_u8; buffer_size];
        #[cfg(test)]
        LAST_COPY_BUFFER_SIZE.with(|size| size.set(buffer_size));
        let mut bytes_copied = 0_u64;
        loop {
            if cancelled.load(Ordering::Acquire) {
                return Err(io::Error::new(io::ErrorKind::Interrupted, "copy cancelled"));
            }
            let count = source_file.read(&mut buffer)?;
            if count == 0 {
                break;
            }
            write_temp_chunk(&mut temp_file, &buffer[..count])?;
            bytes_copied = bytes_copied.checked_add(count as u64).ok_or_else(|| {
                io::Error::new(io::ErrorKind::InvalidData, "copied byte count overflowed")
            })?;
            progress(relative_source, bytes_copied, initial_length);
        }

        temp_file.flush()?;
        temp_file.sync_all()?;
        drop(temp_file);

        let final_metadata = source_file.metadata()?;
        if final_metadata.len() != initial_length
            || final_metadata.modified().ok() != initial_modified
            || bytes_copied != initial_length
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "source file changed while it was being copied",
            ));
        }

        if cancelled.load(Ordering::Acquire) {
            return Err(io::Error::new(io::ErrorKind::Interrupted, "copy cancelled"));
        }

        // Validate accounting before publishing the final name: after publication,
        // reporting must not fail and leave a successful file unaccounted for.
        let (next_files_copied, next_bytes_copied) =
            checked_next_report_counts(report, bytes_copied)?;

        // Linking the temp name to the final name is atomic and never replaces
        // an existing entry. All names are relative to the opened destination Dir.
        destination_dir.hard_link(&temp_name, destination_dir, Path::new(destination_name))?;

        report.files_copied = next_files_copied;
        report.bytes_copied = next_bytes_copied;
        progress(relative_source, bytes_copied, initial_length);
        Ok(())
    }
}

fn copy_directory_contents<F>(
    source_dir: &Dir,
    destination_dir: &Dir,
    relative_prefix: &Path,
    depth: usize,
    cancelled: &AtomicBool,
    progress: &mut F,
    report: &mut CopyDirectoryReport,
) -> io::Result<()>
where
    F: FnMut(&Path, u64, u64),
{
    const MAX_DIRECTORY_DEPTH: usize = 256;
    if cancelled.load(Ordering::Acquire) {
        return Err(io::Error::new(io::ErrorKind::Interrupted, "copy cancelled"));
    }
    if depth > MAX_DIRECTORY_DEPTH {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "directory tree exceeded the maximum supported depth",
        ));
    }

    for entry_result in source_dir.entries()? {
        if cancelled.load(Ordering::Acquire) {
            return Err(io::Error::new(io::ErrorKind::Interrupted, "copy cancelled"));
        }
        let entry = entry_result?;
        let name = entry.file_name();
        let entry_type = entry.file_type()?;
        if entry_type.is_symlink() {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                format!("symbolic links are not copied: {}", name.to_string_lossy()),
            ));
        }

        let relative_path = relative_prefix.join(&name);
        if entry_type.is_dir() {
            let source_child = open_directory_child_no_follow(source_dir, &name)?;
            let destination_child = match destination_dir.symlink_metadata(&name) {
                Ok(metadata) => {
                    if metadata.is_symlink() {
                        return Err(io::Error::new(
                            io::ErrorKind::PermissionDenied,
                            format!(
                                "destination is a symbolic link: {}",
                                relative_path.display()
                            ),
                        ));
                    }
                    open_directory_child_no_follow(destination_dir, &name)?
                }
                Err(error) if error.kind() == io::ErrorKind::NotFound => {
                    destination_dir.create_dir(&name)?;
                    report.directories_created =
                        report.directories_created.checked_add(1).ok_or_else(|| {
                            io::Error::new(io::ErrorKind::InvalidData, "directory count overflowed")
                        })?;
                    open_directory_child_no_follow(destination_dir, &name)?
                }
                Err(error) => return Err(error),
            };
            copy_directory_contents(
                &source_child,
                &destination_child,
                &relative_path,
                depth + 1,
                cancelled,
                progress,
                report,
            )?;
        } else if entry_type.is_file() {
            // A reparse-point file may look like a regular file in enumeration.
            // open_file_child_no_follow inspects the opened handle's attributes.
            CopyFileOperation {
                source_dir,
                destination_dir,
                source_name: &name,
                destination_name: &name,
                relative_source: &relative_path,
                cancelled,
                buffer_limit_bytes: None,
                progress,
                report,
            }
            .run()?;
        } else {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                format!(
                    "unsupported filesystem entry type: {}",
                    relative_path.display()
                ),
            ));
        }
    }
    Ok(())
}

fn path_is_same_or_inside(candidate: &Path, root: &Path) -> bool {
    #[cfg(windows)]
    {
        let candidate = candidate.to_string_lossy().to_lowercase();
        let root = root.to_string_lossy().to_lowercase();
        candidate == root
            || candidate
                .strip_prefix(&root)
                .is_some_and(|suffix| suffix.starts_with('\\') || suffix.starts_with('/'))
    }
    #[cfg(not(windows))]
    {
        candidate == root || candidate.starts_with(root)
    }
}

fn reject_destination_inside_source(source: &Path, destination: &Path) -> io::Result<()> {
    let source_root = fs::canonicalize(source)?;
    let destination_path = if fs::symlink_metadata(destination).is_ok() {
        fs::canonicalize(destination)?
    } else {
        let name = destination
            .file_name()
            .ok_or_else(|| invalid_input("destination directory path must have a final name"))?;
        let parent = destination
            .parent()
            .filter(|value| !value.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        fs::canonicalize(parent)?.join(name)
    };

    if path_is_same_or_inside(&destination_path, &source_root) {
        return Err(invalid_input(
            "destination directory cannot be the source directory or one of its descendants",
        ));
    }
    Ok(())
}

/// Copy a directory tree into an exact destination directory.
///
/// Existing destination directories are merged without overwriting files.
/// The copy is fail-closed for symlinks and Windows reparse points. Every
/// descendant is opened relative to an already-open directory capability;
/// file contents are streamed to exclusive sibling temporaries and published
/// with an atomic no-overwrite hard link. A failure may leave already-completed
/// files and empty directories in place, but never a partially published file.
pub fn copy_directory_with_progress<F>(
    source: &Path,
    destination: &Path,
    cancelled: &AtomicBool,
    mut progress: F,
) -> io::Result<CopyDirectoryReport>
where
    F: FnMut(&Path, u64, u64),
{
    if cancelled.load(Ordering::Acquire) {
        return Err(io::Error::new(io::ErrorKind::Interrupted, "copy cancelled"));
    }
    if source == destination {
        return Err(invalid_input(
            "source and destination directories must differ",
        ));
    }
    reject_destination_inside_source(source, destination)?;
    let source_dir = open_absolute_dir_no_follow(source)?;
    let (destination_dir, destination_created) =
        open_or_create_root_directory_no_follow(destination)?;

    let mut report = CopyDirectoryReport {
        directories_created: u64::from(destination_created),
        ..CopyDirectoryReport::default()
    };
    copy_directory_contents(
        &source_dir,
        &destination_dir,
        Path::new(""),
        0,
        cancelled,
        &mut progress,
        &mut report,
    )?;
    Ok(report)
}

pub fn copy_directory(source: &Path, destination: &Path) -> io::Result<CopyDirectoryReport> {
    let cancelled = AtomicBool::new(false);
    copy_directory_with_progress(source, destination, &cancelled, |_, _, _| {})
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT_TEST_ID: AtomicU64 = AtomicU64::new(0);

    struct TestDir(PathBuf);

    impl TestDir {
        fn new() -> Self {
            let id = NEXT_TEST_ID.fetch_add(1, Ordering::Relaxed);
            let path =
                std::env::temp_dir().join(format!("ace-copy-job-test-{}-{id}", std::process::id()));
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
    fn report_counter_overflow_is_detected_before_publication() {
        let files_overflow = CopyDirectoryReport {
            files_copied: u64::MAX,
            bytes_copied: 0,
            ..CopyDirectoryReport::default()
        };
        assert_eq!(
            checked_next_report_counts(&files_overflow, 1)
                .expect_err("file count overflow must be rejected")
                .kind(),
            io::ErrorKind::InvalidData
        );

        let bytes_overflow = CopyDirectoryReport {
            files_copied: 0,
            bytes_copied: u64::MAX,
            ..CopyDirectoryReport::default()
        };
        assert_eq!(
            checked_next_report_counts(&bytes_overflow, 1)
                .expect_err("byte count overflow must be rejected")
                .kind(),
            io::ErrorKind::InvalidData
        );
    }

    #[test]
    fn buffer_scales_with_available_memory_and_file_size() {
        let low = buffer_size_for(4 * 1024 * 1024 * 1024, 0, 8);
        let high = buffer_size_for(4 * 1024 * 1024 * 1024, 16 * 1024 * 1024 * 1024, 8);
        assert!(high > low);
        assert!(high <= COPY_BUFFER_BYTES);
        assert_eq!(
            buffer_size_for(32 * 1024, 8 * 1024 * 1024 * 1024, 8),
            64 * 1024
        );
    }

    #[test]
    fn rejects_destination_inside_source_tree() {
        let dir = TestDir::new();
        let source = dir.path().join("source");
        let destination = source.join("nested-destination");
        fs::create_dir_all(&source).expect("create source");
        fs::write(source.join("original.txt"), b"original").expect("write source");

        let error = copy_directory(&source, &destination)
            .expect_err("copying a directory into itself must be rejected");

        assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
        assert!(!destination.exists());
        assert_eq!(
            fs::read(source.join("original.txt")).expect("read source"),
            b"original"
        );
    }

    #[test]
    fn rejects_directory_destination_that_resolves_to_source() {
        let dir = TestDir::new();
        let source = dir.path().join("source");
        fs::create_dir(&source).expect("create source");
        fs::write(source.join("keep.txt"), b"keep").expect("write source");

        // A syntactically different path must not bypass the canonical
        // source/destination containment check.
        let destination = source.join(".");
        let error = copy_directory(&source, &destination)
            .expect_err("a destination resolving to the source must be rejected");

        assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
        assert_eq!(
            fs::read(source.join("keep.txt")).expect("read preserved source"),
            b"keep"
        );
    }

    #[test]
    fn pre_cancelled_empty_tree_does_not_create_destination() {
        let dir = TestDir::new();
        let source = dir.path().join("empty-source");
        let destination = dir.path().join("destination");
        fs::create_dir(&source).expect("create empty source");
        let cancelled = AtomicBool::new(true);

        let error = copy_directory_with_progress(&source, &destination, &cancelled, |_, _, _| {})
            .expect_err("pre-cancelled empty tree must not succeed");

        assert_eq!(error.kind(), io::ErrorKind::Interrupted);
        assert!(
            !destination.exists(),
            "cancellation must precede destination creation"
        );
    }

    #[test]
    fn pre_cancelled_empty_tree_preserves_existing_destination() {
        let dir = TestDir::new();
        let source = dir.path().join("empty-source");
        let destination = dir.path().join("existing-destination");
        fs::create_dir(&source).expect("create empty source");
        fs::create_dir(&destination).expect("create destination");
        fs::write(destination.join("keep.txt"), b"keep").expect("write existing file");
        let cancelled = AtomicBool::new(true);

        let error = copy_directory_with_progress(&source, &destination, &cancelled, |_, _, _| {})
            .expect_err("pre-cancelled empty tree must fail");

        assert_eq!(error.kind(), io::ErrorKind::Interrupted);
        assert_eq!(
            fs::read(destination.join("keep.txt")).expect("read preserved file"),
            b"keep"
        );
    }

    #[test]
    fn copies_directory_tree_and_preserves_empty_directories() {
        let dir = TestDir::new();
        let source = dir.path().join("source");
        let destination = dir.path().join("destination");
        fs::create_dir_all(source.join("nested/empty")).expect("create source tree");
        fs::write(source.join("root.txt"), b"root").expect("write root file");
        fs::write(source.join("nested/child.txt"), b"nested").expect("write nested file");

        let report = copy_directory(&source, &destination).expect("copy directory tree");

        assert_eq!(report.files_copied, 2);
        assert!(report.directories_created >= 2);
        assert_eq!(
            fs::read(destination.join("root.txt")).expect("read root"),
            b"root"
        );
        assert_eq!(
            fs::read(destination.join("nested/child.txt")).expect("read nested"),
            b"nested"
        );
        assert!(destination.join("nested/empty").is_dir());
    }

    #[test]
    fn merges_existing_directories_without_overwriting_files() {
        let dir = TestDir::new();
        let source = dir.path().join("source");
        let destination = dir.path().join("destination");
        fs::create_dir_all(&source).expect("create source");
        fs::create_dir_all(&destination).expect("create destination");
        fs::write(source.join("same.txt"), b"new").expect("write source");
        fs::write(destination.join("same.txt"), b"keep").expect("write existing target");

        let error = copy_directory(&source, &destination).expect_err("conflict must fail closed");

        assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(
            fs::read(destination.join("same.txt")).expect("read destination"),
            b"keep"
        );
    }

    #[cfg(unix)]
    #[test]
    fn rejects_symlink_in_source_or_destination_parent_path() {
        use std::os::unix::fs::symlink;

        let dir = TestDir::new();
        let real_source_parent = dir.path().join("real-source");
        let source_alias = dir.path().join("source-alias");
        let real_destination_parent = dir.path().join("real-destination");
        let destination_alias = dir.path().join("destination-alias");
        fs::create_dir_all(&real_source_parent).expect("create source parent");
        fs::create_dir_all(&real_destination_parent).expect("create destination parent");
        fs::write(real_source_parent.join("source.bin"), b"payload").expect("write source");
        symlink(&real_source_parent, &source_alias).expect("create source-parent symlink");
        symlink(&real_destination_parent, &destination_alias)
            .expect("create destination-parent symlink");

        let source_via_link = source_alias.join("source.bin");
        let destination = dir.path().join("ordinary-destination.bin");
        let _error = copy_file(&source_via_link, &destination)
            .expect_err("source parent symlink must be rejected");
        assert!(!destination.exists());

        let source = real_source_parent.join("source.bin");
        let destination_via_link = destination_alias.join("copy.bin");
        let _error = copy_file(&source, &destination_via_link)
            .expect_err("destination parent symlink must be rejected");
        assert!(!real_destination_parent.join("copy.bin").exists());
    }

    #[cfg(unix)]
    #[test]
    fn rejects_symlinks_inside_directory_tree() {
        use std::os::unix::fs::symlink;

        let dir = TestDir::new();
        let source = dir.path().join("source");
        let destination = dir.path().join("destination");
        fs::create_dir_all(&source).expect("create source");
        fs::write(dir.path().join("outside.txt"), b"outside").expect("write outside");
        symlink(dir.path().join("outside.txt"), source.join("link.txt")).expect("create symlink");

        let error = copy_directory(&source, &destination).expect_err("symlink must be rejected");

        assert_eq!(error.kind(), io::ErrorKind::PermissionDenied);
        assert!(!destination.join("link.txt").exists());
    }

    #[test]
    fn cancelled_directory_copy_does_not_publish_a_partial_file() {
        let dir = TestDir::new();
        let source = dir.path().join("source");
        let destination = dir.path().join("destination");
        fs::create_dir_all(&source).expect("create source");
        fs::write(source.join("file.bin"), b"payload").expect("write source");
        let cancelled = AtomicBool::new(true);

        let error = copy_directory_with_progress(&source, &destination, &cancelled, |_, _, _| {})
            .expect_err("cancelled copy must fail");

        assert_eq!(error.kind(), io::ErrorKind::Interrupted);
        assert!(!destination.join("file.bin").exists());
        assert!(
            !destination.exists(),
            "a pre-cancelled copy must not create the destination directory"
        );
    }

    #[test]
    fn planner_selects_a_bounded_buffer_when_device_and_ram_are_unknown() {
        let limits = crate::strategy::PlannerLimits::default();
        let selected = planned_buffer_size(1024);
        assert!(selected > 0);
        assert!(selected <= limits.unknown_memory_budget_bytes as usize);
        assert!(selected <= COPY_BUFFER_BYTES);
        assert!(planned_buffer_size(u64::MAX) <= COPY_BUFFER_BYTES);
        assert!(planned_buffer_size(u64::MAX) > 0);
    }

    #[test]
    fn copies_large_file_byte_for_byte() {
        let dir = TestDir::new();
        let source = dir.path().join("source.bin");
        let destination = dir.path().join("destination.bin");
        let expected = (0..4 * 1024 * 1024)
            .map(|value| (value % 251) as u8)
            .collect::<Vec<_>>();
        fs::write(&source, &expected).expect("write source");

        let report = copy_file(&source, &destination).expect("copy file");

        assert_eq!(report.bytes_copied, expected.len() as u64);
        assert_eq!(fs::read(&destination).expect("read destination"), expected);
        assert_eq!(fs::read(&source).expect("read source"), expected);
    }

    #[test]
    fn existing_destination_is_never_overwritten() {
        let dir = TestDir::new();
        let source = dir.path().join("source.bin");
        let destination = dir.path().join("destination.bin");
        fs::write(&source, b"new data").expect("write source");
        fs::write(&destination, b"keep existing data").expect("write destination");

        let error = copy_file(&source, &destination).expect_err("must report conflict");

        assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(
            fs::read(&destination).expect("read destination"),
            b"keep existing data"
        );
    }

    #[test]
    fn same_path_copy_conflict_preserves_source_and_cleans_private_temp() {
        let dir = TestDir::new();
        let path = dir.path().join("same-file.bin");
        let expected = b"preserve the original bytes".to_vec();
        fs::write(&path, &expected).expect("write source");

        let error =
            copy_file(&path, &path).expect_err("the existing source path must not be overwritten");

        assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(fs::read(&path).expect("read original file"), expected);
        let entries = fs::read_dir(dir.path())
            .expect("read directory")
            .map(|entry| entry.expect("directory entry").file_name())
            .collect::<Vec<_>>();
        assert_eq!(entries, vec![std::ffi::OsString::from("same-file.bin")]);
    }

    #[test]
    fn supports_spaces_and_unicode_in_paths() {
        let dir = TestDir::new();
        let source = dir.path().join("исходный файл с пробелами.txt");
        let destination = dir.path().join("копия с пробелами.txt");
        fs::write(&source, b"ACE").expect("write source");

        copy_file(&source, &destination).expect("copy unicode path");

        assert_eq!(fs::read(&destination).expect("read destination"), b"ACE");
    }

    #[test]
    fn rejects_directory_as_source() {
        let dir = TestDir::new();
        let destination = dir.path().join("out.bin");

        let error = copy_file(dir.path(), &destination).expect_err("directory source must fail");

        assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
        assert!(!destination.exists());
    }

    #[test]
    fn does_not_create_missing_destination_parent() {
        let dir = TestDir::new();
        let source = dir.path().join("source.bin");
        let destination = dir.path().join("missing").join("out.bin");
        fs::write(&source, b"data").expect("write source");

        assert!(copy_file(&source, &destination).is_err());
        assert!(!destination.parent().expect("parent").exists());
    }

    #[test]
    fn cleans_temporary_file_after_source_open_error() {
        let dir = TestDir::new();
        let source = dir.path().join("not-found.bin");
        let destination = dir.path().join("out.bin");

        assert!(copy_file(&source, &destination).is_err());
        let entries = fs::read_dir(dir.path()).expect("read directory").count();
        assert_eq!(entries, 0);
    }

    #[test]
    fn destination_created_during_copy_is_never_overwritten() {
        let dir = TestDir::new();
        let source = dir.path().join("source.bin");
        let destination = dir.path().join("destination.bin");
        fs::write(&source, vec![0x5a; COPY_BUFFER_BYTES + 1]).expect("write source");
        let cancelled = AtomicBool::new(false);
        let mut destination_created = false;

        let error = copy_file_with_progress(&source, &destination, &cancelled, |copied, _| {
            if copied > 0 && !destination_created {
                fs::write(&destination, b"concurrent destination").expect("create destination");
                destination_created = true;
            }
        })
        .expect_err("publication must fail when destination appears during copy");

        assert!(destination_created);
        assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(
            fs::read(&destination).expect("read concurrent destination"),
            b"concurrent destination"
        );
        let names = fs::read_dir(dir.path())
            .expect("read test directory")
            .map(|entry| entry.expect("directory entry").file_name())
            .collect::<Vec<_>>();
        assert_eq!(names.len(), 2, "source and concurrent destination only");
        assert!(
            names
                .iter()
                .all(|name| !name.to_string_lossy().contains(".ace-tmp-"))
        );
    }

    #[test]
    fn cancellation_after_first_write_cleans_temp_and_does_not_publish() {
        let dir = TestDir::new();
        let source = dir.path().join("source.bin");
        let destination = dir.path().join("destination.bin");
        fs::write(&source, vec![0x31; COPY_BUFFER_BYTES * 2 + 17]).expect("write source");
        let cancelled = AtomicBool::new(false);
        let mut cancellation_requested = false;

        let error = copy_file_with_progress(&source, &destination, &cancelled, |copied, _| {
            if copied > 0 && !cancellation_requested {
                cancelled.store(true, Ordering::Release);
                cancellation_requested = true;
            }
        })
        .expect_err("cancellation during streaming must stop before publication");

        assert!(cancellation_requested);
        assert_eq!(error.kind(), io::ErrorKind::Interrupted);
        assert!(!destination.exists());
        let names = fs::read_dir(dir.path())
            .expect("read test directory")
            .map(|entry| entry.expect("directory entry").file_name())
            .collect::<Vec<_>>();
        assert_eq!(names, vec![std::ffi::OsString::from("source.bin")]);
    }

    #[cfg(unix)]
    #[test]
    fn rejects_symlink_source() {
        use std::os::unix::fs::symlink;

        let dir = TestDir::new();
        let real = dir.path().join("real.bin");
        let link = dir.path().join("link.bin");
        let destination = dir.path().join("out.bin");
        fs::write(&real, b"data").expect("write source");
        symlink(&real, &link).expect("create symlink");

        let _error = copy_file(&link, &destination).expect_err("symlink must be rejected");

        assert!(!destination.exists());
    }

    #[test]
    fn cancellation_cleans_temp_and_does_not_publish_destination() {
        let dir = TestDir::new();
        let source = dir.path().join("source.bin");
        let destination = dir.path().join("destination.bin");
        fs::write(&source, b"data to cancel").expect("write source");
        let cancelled = AtomicBool::new(true);

        let error = copy_file_with_progress(&source, &destination, &cancelled, |_, _| {})
            .expect_err("pre-cancelled copy must stop");

        assert_eq!(error.kind(), io::ErrorKind::Interrupted);
        assert!(!destination.exists());
        assert_eq!(
            fs::read_dir(dir.path())
                .expect("read test directory")
                .count(),
            1,
            "only the original source may remain"
        );
    }

    #[test]
    fn temp_name_is_removed_after_publication() {
        let dir = TestDir::new();
        let source = dir.path().join("source.bin");
        let destination = dir.path().join("destination.bin");
        fs::write(&source, b"data").expect("write source");

        copy_file(&source, &destination).expect("copy file");

        let names = fs::read_dir(dir.path())
            .expect("read directory")
            .map(|entry| entry.expect("directory entry").file_name())
            .collect::<Vec<_>>();
        assert_eq!(names.len(), 2);
        assert!(
            names
                .iter()
                .all(|name| !name.to_string_lossy().contains(".ace-tmp-"))
        );
    }

    #[cfg(windows)]
    #[test]
    fn opened_directory_handle_blocks_rename_until_dropped() {
        let temp = TestDir::new();
        let child = temp.path().join("child");
        let moved = temp.path().join("moved");
        fs::create_dir(&child).expect("create child directory");

        let opened = open_absolute_dir_no_follow(&child).expect("open child capability");
        let error = fs::rename(&child, &moved)
            .expect_err("an opened capability directory must deny delete/rename sharing");
        assert_eq!(
            error.raw_os_error(),
            Some(32),
            "expected ERROR_SHARING_VIOLATION"
        );

        drop(opened);
        fs::rename(&child, &moved).expect("rename should succeed after capability is dropped");
    }

    #[test]
    fn simultaneous_same_name_copies_publish_exactly_one_complete_file() {
        use std::sync::{Arc, Barrier};
        use std::thread;

        let dir = TestDir::new();
        let source = dir.path().join("source.bin");
        let destination = dir.path().join("shared destination.bin");
        let expected = vec![0xA7; 2 * 1024 * 1024];
        fs::write(&source, &expected).expect("write source");

        let workers = 8;
        let barrier = Arc::new(Barrier::new(workers));
        let handles = (0..workers)
            .map(|_| {
                let source = source.clone();
                let destination = destination.clone();
                let barrier = Arc::clone(&barrier);
                thread::spawn(move || {
                    barrier.wait();
                    copy_file(&source, &destination).map(|_| ())
                })
            })
            .collect::<Vec<_>>();

        let results = handles
            .into_iter()
            .map(|handle| handle.join().expect("copy worker must not panic"))
            .collect::<Vec<_>>();
        assert_eq!(results.iter().filter(|result| result.is_ok()).count(), 1);
        assert_eq!(
            results
                .iter()
                .filter(|result| {
                    result
                        .as_ref()
                        .is_err_and(|error| error.kind() == io::ErrorKind::AlreadyExists)
                })
                .count(),
            workers - 1
        );
        assert_eq!(
            fs::read(&destination).expect("published destination"),
            expected
        );
        let names = fs::read_dir(dir.path())
            .expect("read directory")
            .map(|entry| entry.expect("entry").file_name())
            .collect::<Vec<_>>();
        assert_eq!(names.len(), 2, "source and destination only");
        assert!(
            names
                .iter()
                .all(|name| !name.to_string_lossy().contains(".ace-tmp-"))
        );
    }

    #[test]
    fn final_name_is_never_visible_until_the_entire_file_is_ready() {
        use std::sync::Arc;
        use std::sync::atomic::AtomicBool as Flag;
        use std::thread;

        let dir = TestDir::new();
        let source = dir.path().join("large-source.bin");
        let destination = dir.path().join("published.bin");
        let expected_len = 32 * 1024 * 1024_u64;
        let source_file = File::create(&source).expect("create sparse source");
        source_file
            .set_len(expected_len)
            .expect("size sparse source");
        drop(source_file);

        let finished = Arc::new(Flag::new(false));
        let invalid = Arc::new(Flag::new(false));
        let watcher = {
            let destination = destination.clone();
            let finished = Arc::clone(&finished);
            let invalid = Arc::clone(&invalid);
            thread::spawn(move || {
                while !finished.load(Ordering::Acquire) {
                    if let Ok(metadata) = fs::metadata(&destination)
                        && metadata.len() != expected_len
                    {
                        invalid.store(true, Ordering::Release);
                    }
                    thread::yield_now();
                }
                if let Ok(metadata) = fs::metadata(&destination)
                    && metadata.len() != expected_len
                {
                    invalid.store(true, Ordering::Release);
                }
            })
        };

        let result = copy_file(&source, &destination);
        finished.store(true, Ordering::Release);
        watcher.join().expect("observer must not panic");
        result.expect("copy sparse source");
        assert!(!invalid.load(Ordering::Acquire));
        assert_eq!(
            fs::metadata(&destination).expect("metadata").len(),
            expected_len
        );
    }

    #[test]
    fn partial_write_storage_full_and_disconnect_errors_clean_up_temp_files() {
        let dir = TestDir::new();
        let source = dir.path().join("source.bin");
        let destination = dir.path().join("destination.bin");
        fs::write(&source, vec![0x55; 1024 * 1024]).expect("write source");
        fs::write(&destination, b"preserve foreign content").expect("write destination");

        for kind in [io::ErrorKind::StorageFull, io::ErrorKind::BrokenPipe] {
            INJECTED_TEMP_WRITE_FAILURE.with(|failure| failure.set(Some((17, kind))));
            let error = copy_file(&source, &destination)
                .expect_err("injected write failure must abort the copy");
            INJECTED_TEMP_WRITE_FAILURE.with(|failure| failure.set(None));

            assert_eq!(error.kind(), kind);
            assert_eq!(
                fs::read(&destination).expect("read destination"),
                b"preserve foreign content"
            );
            let names = fs::read_dir(dir.path())
                .expect("read directory")
                .map(|entry| entry.expect("entry").file_name())
                .collect::<Vec<_>>();
            assert_eq!(names.len(), 2, "source and destination only");
            assert!(
                names
                    .iter()
                    .all(|name| !name.to_string_lossy().contains(".ace-tmp-"))
            );
        }
    }

    #[test]
    fn panic_during_streaming_unwinds_and_removes_private_temporary_file() {
        use std::panic::{AssertUnwindSafe, catch_unwind};

        let dir = TestDir::new();
        let source = dir.path().join("source.bin");
        let destination = dir.path().join("destination.bin");
        fs::write(&source, vec![0x29; 1024 * 1024]).expect("write source");
        let cancelled = AtomicBool::new(false);

        let result = catch_unwind(AssertUnwindSafe(|| {
            let _ = copy_file_with_progress(&source, &destination, &cancelled, |copied, _| {
                if copied > 0 {
                    panic!("injected worker panic");
                }
            });
        }));

        assert!(result.is_err());
        assert!(!destination.exists());
        let names = fs::read_dir(dir.path())
            .expect("read directory")
            .map(|entry| entry.expect("entry").file_name())
            .collect::<Vec<_>>();
        assert_eq!(names, vec![std::ffi::OsString::from("source.bin")]);
    }

    #[cfg(unix)]
    #[test]
    fn source_mutation_during_copy_is_detected_before_publication() {
        let dir = TestDir::new();
        let source = dir.path().join("source.bin");
        let destination = dir.path().join("destination.bin");
        fs::write(&source, vec![0x42; 512 * 1024]).expect("write source");
        let cancelled = AtomicBool::new(false);
        let mut changed = false;

        let error = copy_file_with_progress(&source, &destination, &cancelled, |copied, _| {
            if copied > 0 && !changed {
                fs::write(&source, b"source changed during the copy").expect("mutate source");
                changed = true;
            }
        })
        .expect_err("source mutation must be detected");

        assert!(changed);
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
        assert!(!destination.exists());
        let names = fs::read_dir(dir.path())
            .expect("read directory")
            .map(|entry| entry.expect("entry").file_name())
            .collect::<Vec<_>>();
        assert_eq!(names, vec![std::ffi::OsString::from("source.bin")]);
    }

    #[cfg(windows)]
    #[test]
    fn source_handle_prevents_writes_and_renames_until_copy_finishes() {
        let dir = TestDir::new();
        let source = dir.path().join("source.bin");
        let destination = dir.path().join("destination.bin");
        fs::write(&source, vec![0x42; 512 * 1024]).expect("write source");
        let cancelled = AtomicBool::new(false);
        let mut writer_blocked = false;
        let mut rename_blocked = false;
        let moved = dir.path().join("source-moved.bin");

        copy_file_with_progress(&source, &destination, &cancelled, |copied, _| {
            if copied > 0 && !writer_blocked {
                let error = fs::write(&source, b"concurrent mutation")
                    .expect_err("source write must be denied while the copy handle is open");
                assert_eq!(error.raw_os_error(), Some(32));
                let rename_error = fs::rename(&source, &moved)
                    .expect_err("source rename must be denied while the copy handle is open");
                assert_eq!(rename_error.raw_os_error(), Some(32));
                writer_blocked = true;
                rename_blocked = true;
            }
        })
        .expect("copy while source is held read-only");

        assert!(writer_blocked);
        assert!(rename_blocked);
        assert!(source.exists());
        assert_eq!(
            fs::metadata(&destination).expect("metadata").len(),
            512 * 1024
        );
    }

    #[cfg(windows)]
    #[test]
    fn rejects_windows_junctions_as_reparse_points() {
        use std::process::Command;

        let dir = TestDir::new();
        let real_parent = dir.path().join("real-parent");
        let alias_parent = dir.path().join("junction-parent");
        let destination = dir.path().join("copy.bin");
        fs::create_dir(&real_parent).expect("create real parent");
        fs::write(real_parent.join("source.bin"), b"payload").expect("write source");

        let status = Command::new("cmd")
            .args(["/C", "mklink", "/J"])
            .arg(&alias_parent)
            .arg(&real_parent)
            .status()
            .expect("start junction command");
        assert!(
            status.success(),
            "Windows runner must create the test junction"
        );

        let error = copy_file(&alias_parent.join("source.bin"), &destination)
            .expect_err("junction in source path must be rejected");
        assert!(
            matches!(
                error.kind(),
                io::ErrorKind::PermissionDenied | io::ErrorKind::NotFound | io::ErrorKind::Other
            ) || error.raw_os_error() == Some(681),
            "unexpected junction rejection: {error}"
        );
        assert!(!destination.exists());
    }

    #[test]
    fn large_sparse_file_copy_uses_only_the_configured_worker_buffer() {
        let dir = TestDir::new();
        let source = dir.path().join("large-sparse.bin");
        let destination = dir.path().join("large-copy.bin");
        let expected_len = 16 * 1024 * 1024_u64;
        let source_file = File::create(&source).expect("create sparse source");
        source_file
            .set_len(expected_len)
            .expect("size sparse source");
        drop(source_file);

        let cancelled = AtomicBool::new(false);
        LAST_COPY_BUFFER_SIZE.with(|size| size.set(0));
        let report =
            copy_file_with_buffer_limit(&source, &destination, &cancelled, 64 * 1024, |_, _| {})
                .expect("stream large sparse file");
        let observed = LAST_COPY_BUFFER_SIZE.with(std::cell::Cell::get);

        assert_eq!(report.bytes_copied, expected_len);
        assert_eq!(observed, 64 * 1024);
        assert_eq!(
            fs::metadata(&destination).expect("metadata").len(),
            expected_len
        );
    }

    #[test]
    fn parent_components_are_normalized_without_traversing_untrusted_directories() {
        let dir = TestDir::new();
        let source = dir.path().join("source.bin");
        let destination = dir.path().join("destination.bin");
        let intermediary = dir.path().join("intermediary");
        fs::create_dir(&intermediary).expect("create intermediary");
        fs::write(&source, b"path normalization payload").expect("write source");

        let source_with_parent = intermediary.join("..").join("source.bin");
        let destination_with_parent = intermediary.join("..").join("destination.bin");
        copy_file(&source_with_parent, &destination_with_parent)
            .expect("normalized parent components should stay rooted");

        assert_eq!(
            fs::read(&destination).expect("read destination"),
            b"path normalization payload"
        );
    }

    #[cfg(windows)]
    #[test]
    fn rejects_drive_relative_paths() {
        let error = split_absolute_path(Path::new(r"C:..\\Windows\\System32"))
            .expect_err("drive-relative paths are ambiguous and must be rejected");
        assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
    }

    #[cfg(windows)]
    #[test]
    fn rejects_junctions_inside_source_directory_trees() {
        use std::process::Command;

        let dir = TestDir::new();
        let source = dir.path().join("source");
        let outside = dir.path().join("outside");
        let destination = dir.path().join("destination");
        let junction = source.join("junction-to-outside");
        fs::create_dir(&source).expect("create source");
        fs::create_dir(&outside).expect("create outside");
        fs::write(outside.join("secret.txt"), b"outside payload").expect("write outside file");

        let status = Command::new("cmd")
            .args(["/C", "mklink", "/J"])
            .arg(&junction)
            .arg(&outside)
            .status()
            .expect("start junction command");
        assert!(
            status.success(),
            "Windows runner must create a directory junction"
        );

        let error = copy_directory(&source, &destination)
            .expect_err("source-tree junction must be rejected");
        assert_eq!(error.kind(), io::ErrorKind::PermissionDenied);
        assert!(!destination.join("junction-to-outside/secret.txt").exists());
    }
}
