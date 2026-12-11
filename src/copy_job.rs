use std::ffi::{OsStr, OsString};
use std::fs::{self, File, Metadata, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use cap_fs_ext::{FollowSymlinks, OpenOptionsFollowExt, OpenOptionsMaybeDirExt};
use cap_std::ambient_authority;
use cap_std::fs::{Dir, OpenOptions as CapOpenOptions};

const COPY_BUFFER_BYTES: usize = 1024 * 1024;
const MAX_TEMP_ATTEMPTS: u32 = 128;
static NEXT_TEMP_ID: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CopyFileReport {
    pub source: PathBuf,
    pub destination: PathBuf,
    pub bytes_copied: u64,
}

struct TempPathGuard(PathBuf);

impl Drop for TempPathGuard {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

fn invalid_input(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message)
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

fn reject_link_components(path: &Path) -> io::Result<()> {
    let absolute = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()?.join(path)
    };
    let mut current = PathBuf::new();
    for component in absolute.components() {
        match component {
            Component::Prefix(_) | Component::RootDir | Component::CurDir => {
                current.push(component.as_os_str());
            }
            Component::ParentDir => {
                current.push(component.as_os_str());
            }
            Component::Normal(_) => current.push(component.as_os_str()),
        }
        match fs::symlink_metadata(&current) {
            Ok(metadata) if is_reparse_or_symlink(&metadata) => {
                return Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    format!(
                        "refusing to traverse a symbolic link or reparse point: {}",
                        current.display()
                    ),
                ));
            }
            Ok(_) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => break,
            Err(error) => return Err(error),
        }
    }
    Ok(())
}

fn create_sibling_temp(
    parent: &Path,
    destination_name: &std::ffi::OsStr,
) -> io::Result<(PathBuf, File)> {
    for _ in 0..MAX_TEMP_ATTEMPTS {
        let id = NEXT_TEMP_ID.fetch_add(1, Ordering::Relaxed);
        let mut name = std::ffi::OsString::from(".");
        name.push(destination_name);
        name.push(format!(".ace-tmp-{}-{id}", std::process::id()));
        let path = parent.join(name);
        match OpenOptions::new()
            .write(true)
            .read(true)
            .create_new(true)
            .open(&path)
        {
            Ok(file) => return Ok((path, file)),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    }
    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "unable to allocate a unique temporary file beside the destination",
    ))
}

/// Copy one regular file using bounded streaming I/O.
///
/// Publication uses a same-directory hard link, which atomically fails if the
/// destination name already exists. The temp file is removed on every exit path.
///
/// IMPORTANT: component checks are currently path-based preflight checks. They
/// reject observed symlinks/reparse points but do not yet close concurrent
/// ancestor-replacement (TOCTOU) races. Do not claim race-free path safety until
/// the handle-relative implementation and its regression tests are added.
pub fn copy_file(source: &Path, destination: &Path) -> io::Result<CopyFileReport> {
    let cancelled = AtomicBool::new(false);
    copy_file_with_progress(source, destination, &cancelled, |_, _| {})
}

/// Copy a file while reporting byte progress and observing a cooperative cancel flag.
/// The destination is never published before the complete write and flush succeed.
pub fn copy_file_with_progress<F>(
    source: &Path,
    destination: &Path,
    cancelled: &AtomicBool,
    mut progress: F,
) -> io::Result<CopyFileReport>
where
    F: FnMut(u64, u64),
{
    let source_metadata = fs::symlink_metadata(source)?;
    if is_reparse_or_symlink(&source_metadata) {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "refusing to copy a symbolic link or reparse point as a regular file",
        ));
    }
    if !source_metadata.is_file() {
        return Err(invalid_input("source must be a regular file"));
    }
    reject_link_components(source)?;

    let destination_name = destination
        .file_name()
        .ok_or_else(|| invalid_input("destination must name a file"))?;
    let parent = destination
        .parent()
        .filter(|value| !value.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    reject_link_components(parent)?;

    match fs::symlink_metadata(destination) {
        Ok(_) => {
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                "destination already exists",
            ));
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }

    let mut source_file = File::open(source)?;
    let opened_metadata = source_file.metadata()?;
    if !opened_metadata.is_file() {
        return Err(invalid_input("opened source is not a regular file"));
    }
    if is_reparse_or_symlink(&opened_metadata) {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "opened source is a reparse point",
        ));
    }
    let initial_length = opened_metadata.len();
    let initial_modified = opened_metadata.modified().ok();

    let (temp_path, mut temp_file) = create_sibling_temp(parent, destination_name)?;
    let _temp_guard = TempPathGuard(temp_path.clone());
    let mut buffer = vec![0_u8; COPY_BUFFER_BYTES];
    let mut bytes_copied = 0_u64;

    loop {
        if cancelled.load(Ordering::Acquire) {
            return Err(io::Error::new(io::ErrorKind::Interrupted, "copy cancelled"));
        }
        let count = source_file.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        temp_file.write_all(&buffer[..count])?;
        bytes_copied = bytes_copied.checked_add(count as u64).ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidData, "copied byte count overflowed")
        })?;
        progress(bytes_copied, initial_length);
    }

    if bytes_copied == 0 {
        progress(0, initial_length);
    }
    temp_file.flush()?;
    temp_file.sync_all()?;
    drop(temp_file);

    let final_metadata = source_file.metadata()?;
    let final_modified = final_metadata.modified().ok();
    if final_metadata.len() != initial_length || final_modified != initial_modified {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "source file changed while it was being copied",
        ));
    }
    if bytes_copied != initial_length {
        return Err(io::Error::new(
            io::ErrorKind::UnexpectedEof,
            "source length changed or the read was incomplete",
        ));
    }

    if cancelled.load(Ordering::Acquire) {
        return Err(io::Error::new(io::ErrorKind::Interrupted, "copy cancelled"));
    }

    // Hard-link creation is atomic and never replaces an existing destination.
    // If the filesystem does not support hard links, fail closed (no rename fallback).
    fs::hard_link(&temp_path, destination)?;

    Ok(CopyFileReport {
        source: source.to_path_buf(),
        destination: destination.to_path_buf(),
        bytes_copied,
    })
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CopyDirectoryReport {
    pub files_copied: u64,
    pub directories_created: u64,
    pub bytes_copied: u64,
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
    let mut options = CapOpenOptions::new();
    options.read(true).follow(FollowSymlinks::No);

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

fn open_root_directory_no_follow(path: &Path) -> io::Result<Dir> {
    let name = path
        .file_name()
        .ok_or_else(|| invalid_input("directory path must have a final name"))?;
    let parent = path
        .parent()
        .filter(|value| !value.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));

    // Ancestor components before the selected root are checked before opening.
    // Once opened, all descendants are accessed relative to stable directory handles.
    reject_link_components(parent)?;
    let parent_dir = Dir::open_ambient_dir(parent, ambient_authority())?;
    open_directory_child_no_follow(&parent_dir, name)
}

fn open_or_create_root_directory_no_follow(path: &Path) -> io::Result<(Dir, bool)> {
    let name = path
        .file_name()
        .ok_or_else(|| invalid_input("destination directory path must have a final name"))?;
    let parent = path
        .parent()
        .filter(|value| !value.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));

    reject_link_components(parent)?;
    let parent_dir = Dir::open_ambient_dir(parent, ambient_authority())?;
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

fn copy_capability_file<F>(
    source_dir: &Dir,
    destination_dir: &Dir,
    source_name: &OsStr,
    relative_source: &Path,
    cancelled: &AtomicBool,
    progress: &mut F,
    report: &mut CopyDirectoryReport,
) -> io::Result<()>
where
    F: FnMut(&Path, u64, u64),
{
    let mut source_file = open_file_child_no_follow(source_dir, source_name)?;
    let initial_metadata = source_file.metadata()?;
    let initial_length = initial_metadata.len();
    let initial_modified = initial_metadata.modified().ok();

    let (temp_name, mut temp_file) = create_capability_temp(destination_dir, source_name)?;
    let _temp_guard = CapabilityTempGuard {
        directory: destination_dir,
        name: temp_name.clone(),
    };

    let mut buffer = vec![0_u8; COPY_BUFFER_BYTES];
    let mut bytes_copied = 0_u64;
    loop {
        if cancelled.load(Ordering::Acquire) {
            return Err(io::Error::new(io::ErrorKind::Interrupted, "copy cancelled"));
        }
        let count = source_file.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        temp_file.write_all(&buffer[..count])?;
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

    // Linking the temp name to the final name is atomic and never replaces
    // an existing entry. All names are relative to the opened destination Dir.
    destination_dir.hard_link(&temp_name, destination_dir, Path::new(source_name))?;

    report.files_copied = report
        .files_copied
        .checked_add(1)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "file count overflowed"))?;
    report.bytes_copied = report
        .bytes_copied
        .checked_add(bytes_copied)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "byte count overflowed"))?;
    progress(relative_source, bytes_copied, initial_length);
    Ok(())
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
            copy_capability_file(
                source_dir,
                destination_dir,
                &name,
                &relative_path,
                cancelled,
                progress,
                report,
            )?;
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
    if source == destination {
        return Err(invalid_input(
            "source and destination directories must differ",
        ));
    }
    reject_destination_inside_source(source, destination)?;
    let source_dir = open_root_directory_no_follow(source)?;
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
        assert_eq!(
            fs::read_dir(&destination)
                .expect("read destination")
                .count(),
            0
        );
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

        let error = copy_file(&link, &destination).expect_err("symlink must be rejected");

        assert_eq!(error.kind(), io::ErrorKind::PermissionDenied);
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
}
