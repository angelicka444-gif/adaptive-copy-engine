use std::env;
use std::io;
use std::path::PathBuf;
use std::process;
use std::sync::atomic::{AtomicBool, Ordering};

use adaptive_copy_engine::copy_job::{copy_directory_with_progress, copy_file_with_progress};

static CANCELLED: AtomicBool = AtomicBool::new(false);

#[cfg(windows)]
unsafe extern "system" {
    fn SetConsoleCtrlHandler(
        handler: Option<unsafe extern "system" fn(u32) -> i32>,
        add: i32,
    ) -> i32;
}

#[cfg(windows)]
unsafe extern "system" fn console_ctrl_handler(event: u32) -> i32 {
    // CTRL_C_EVENT, CTRL_BREAK_EVENT, CTRL_CLOSE_EVENT, CTRL_LOGOFF_EVENT,
    // CTRL_SHUTDOWN_EVENT. Do not perform I/O or cleanup in the OS callback.
    if matches!(event, 0 | 1 | 2 | 5 | 6) {
        CANCELLED.store(true, Ordering::Release);
        1
    } else {
        0
    }
}

#[cfg(unix)]
unsafe extern "C" {
    fn signal(signal_number: i32, handler: usize) -> usize;
}

#[cfg(unix)]
extern "C" fn unix_signal_handler(_signal_number: i32) {
    // Keep the signal handler async-signal-safe: only set an atomic flag.
    CANCELLED.store(true, Ordering::Release);
}

fn install_ctrl_handler() -> io::Result<()> {
    #[cfg(windows)]
    {
        // SAFETY: the callback is static, has the Win32 console-handler ABI,
        // performs only an atomic store, and remains valid for process lifetime.
        let installed = unsafe { SetConsoleCtrlHandler(Some(console_ctrl_handler), 1) };
        if installed == 0 {
            return Err(io::Error::last_os_error());
        }
    }

    #[cfg(unix)]
    {
        // SAFETY: signal receives a process-lifetime C-ABI callback that only
        // updates an AtomicBool. SIGINT=2 and SIGTERM=15 on supported Unix OSes.
        unsafe {
            signal(2, unix_signal_handler as *const () as usize);
            signal(15, unix_signal_handler as *const () as usize);
        }
    }

    Ok(())
}

fn usage() {
    println!("ACE — Adaptive Copy Engine");
    println!("Usage:");
    println!("  ace copy <source-file-or-directory> <destination>");
    println!("  ace --version");
    println!("  ace --help");
}

fn main() {
    let mut args = env::args_os();
    let _program = args.next();

    let Some(command) = args.next() else {
        usage();
        process::exit(64);
    };

    if command == "--help" || command == "-h" {
        usage();
        return;
    }
    if command == "--version" || command == "-V" {
        println!("ace {}", env!("CARGO_PKG_VERSION"));
        return;
    }
    if command != "copy" {
        eprintln!("unknown command");
        usage();
        process::exit(64);
    }

    let Some(source) = args.next() else {
        eprintln!("missing source path");
        usage();
        process::exit(64);
    };
    let Some(destination) = args.next() else {
        eprintln!("missing destination path");
        usage();
        process::exit(64);
    };
    if args.next().is_some() {
        eprintln!("too many arguments");
        usage();
        process::exit(64);
    }

    let source = PathBuf::from(source);
    let destination = PathBuf::from(destination);
    let source_kind = match std::fs::symlink_metadata(&source) {
        Ok(metadata) if metadata.is_dir() => Some(true),
        Ok(metadata) if metadata.is_file() => Some(false),
        Ok(_) => {
            eprintln!("Source must be a regular file or directory.");
            process::exit(1);
        }
        Err(error) => {
            eprintln!("Cannot inspect source: {error}");
            process::exit(1);
        }
    };

    if let Err(error) = install_ctrl_handler() {
        eprintln!("Cannot install Ctrl+C handler: {error}");
        process::exit(1);
    }

    println!("Copy started. Press Ctrl+C to cancel safely.");
    let result = if source_kind == Some(true) {
        copy_directory_with_progress(&source, &destination, &CANCELLED, |_, _, _| {}).map(
            |report| {
                println!(
                    "Copied {} files ({} bytes), created {} directories: {} -> {}",
                    report.files_copied,
                    report.bytes_copied,
                    report.directories_created,
                    source.display(),
                    destination.display()
                );
            },
        )
    } else {
        copy_file_with_progress(&source, &destination, &CANCELLED, |_, _| {}).map(|report| {
            println!(
                "Copied {} bytes: {} -> {}",
                report.bytes_copied,
                report.source.display(),
                report.destination.display()
            );
        })
    };

    if CANCELLED.load(Ordering::Acquire) {
        eprintln!(
            "Copy cancelled. Completed files are preserved; the active temporary file is cleaned up."
        );
        process::exit(130);
    }

    match result {
        Ok(()) => {}
        Err(error) => {
            if error.kind() == io::ErrorKind::Interrupted {
                eprintln!(
                    "Copy cancelled. Completed files are preserved; the active temporary file is cleaned up."
                );
                process::exit(130);
            }
            eprintln!("Copy failed ({}): {}", source.display(), error);
            process::exit(if error.kind() == io::ErrorKind::AlreadyExists {
                2
            } else {
                1
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn console_interrupt_sets_flag_and_copy_stops_before_publishing() {
        let root = std::env::temp_dir().join(format!("ace-cli-cancel-{}", process::id()));
        fs::create_dir_all(&root).expect("create test directory");
        let source = root.join("source.bin");
        let destination = root.join("destination.bin");
        fs::write(&source, b"payload").expect("write source");
        CANCELLED.store(false, Ordering::Release);

        #[cfg(windows)]
        {
            // SAFETY: invoke the same static callback registered with Win32.
            assert_eq!(unsafe { console_ctrl_handler(0) }, 1);
        }
        #[cfg(unix)]
        unix_signal_handler(2);

        assert!(CANCELLED.load(Ordering::Acquire));
        let result = copy_file_with_progress(&source, &destination, &CANCELLED, |_, _| {});
        assert_eq!(
            result.expect_err("cancelled copy must stop").kind(),
            io::ErrorKind::Interrupted
        );
        assert!(!destination.exists());

        CANCELLED.store(false, Ordering::Release);
        fs::remove_dir_all(root).expect("remove test directory");
    }
}
