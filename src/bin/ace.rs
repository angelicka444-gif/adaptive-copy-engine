use std::env;
use std::path::PathBuf;
use std::process;

use adaptive_copy_engine::copy_job::copy_file;

fn usage() {
    println!("ACE — Adaptive Copy Engine");
    println!("Usage:");
    println!("  ace copy <source-file> <destination-file>");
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
    match copy_file(&source, &destination) {
        Ok(report) => {
            println!(
                "Copied {} bytes: {} -> {}",
                report.bytes_copied,
                report.source.display(),
                report.destination.display()
            );
        }
        Err(error) => {
            eprintln!(
                "Copy failed ({}): {}",
                source.display(),
                error
            );
            process::exit(if error.kind() == std::io::ErrorKind::AlreadyExists {
                2
            } else {
                1
            });
        }
    }
}
