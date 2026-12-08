# Project status

**Status:** early C++17 prototype; not release-ready. **Repository:** https://github.com/angelicka444-gif/adaptive-copy-engine. **Branch:** main. **Status refreshed:** 2026-12-08.

## Implemented
- Portable StrategyPlanner with bounded queue/buffer planning.
- Workload scanner: recursive/nonrecursive regular-file enumeration, inclusive size thresholds, issue collection, checked uint64 aggregation, symlink avoidance, and a Windows reparse-point check in source. Iterator-advancement errors now fail closed; a POSIX permission-denied regression test covers that path.
- Deterministic planner, scanner and CopyJob test executables registered in the root CMake project.
- First CopyJob primitive: bounded-buffer single-file copy, exclusive sibling temporary file, flush/fsync, source size/timestamp recheck, atomic hard-link publication without overwrite, cancellation cleanup.
- Minimal `ace_cli copy <source> <destination>` command; StrategyPlanner supplies a conservative buffer size when device identity is unknown. CLI returns distinct exit codes for success, failure, conflict, cancellation and usage.

## Verification evidence and limitations
- Prior scanner GCC 14.2 Release, Clang 17 Release and GCC Debug ASan+UBSan results came from a standalone harness, not a clean build of the exact full repository snapshot.
- A clean full-root CMake build and all four CTest targets pass on Ubuntu/GCC 15.2.0, Ubuntu/Clang and Windows/MSVC 19.52.37029.0 (4/4 tests per job) at commit `52b571a236e0bbaeaf98d8d18ca6c12ab861642a`.
- GitHub Actions now separates repository-integrity checks from the C++ matrix; the C++ matrix skips documentation-only changes and remains active for build/source/test changes.
- Measured clean-build steps: Linux configure 1.4–2.6 s, compile 3.0–3.7 s, CTest 0.5–0.8 s; Windows/MSVC configure 11.5 s, compile 10.4 s, CTest 0.9 s. No compiler cache is enabled because the current compile workload is too small to justify cache restore/save complexity.
- CI compilation is not Windows 10/11 runtime evidence. Win32 reparse-point behavior, Windows ACL denial, deterministic entry-status/file-disappearance injection, and concurrent tree mutation remain unverified.
- CopyOneFile is implemented but CI is the only execution evidence so far; it has not been run on the owner's Windows systems. Directory-tree copy, per-file batch summary, in-flight cancellation stress, hash verification, device discovery, physical-device benchmark, GUI, Explorer extension and installer remain absent.

## Current development priority
Main product track: issue #2 — implement the first safe end-to-end CopyJob and minimal CLI.
- Safe temporary-file write and final publication.
- Never overwrite existing destinations by default.
- Directory-tree copy, bounded resources, cancellation and per-file outcomes.
- Automated correctness/failure tests and a minimal CLI.

Parallel QA track: issue #1 — exact-root build evidence and deterministic scanner error/race coverage. This track should not block independent CopyJob work unless a demonstrated scanner defect directly affects the chosen traversal path.

## Not implemented
Directory-tree copy, per-file batch summary, in-flight cancellation stress, hash verification, Windows 10/11 runtime validation, device discovery, Explorer integration, installer and physical benchmarks.

## Licensing
Project licence remains unselected. No LICENSE file or MIT claim. No FastCopy source imported.
