use std::fs::{self, File, Metadata, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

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
