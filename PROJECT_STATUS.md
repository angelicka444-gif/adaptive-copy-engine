# Project status

**Status:** early C++17 prototype; not release-ready. **Repository:** https://github.com/angelicka444-gif/adaptive-copy-engine. **Branch:** main. **Status refreshed:** 2026-12-08.

## Implemented
- Portable StrategyPlanner with bounded queue/buffer planning.
- Workload scanner: recursive/nonrecursive regular-file enumeration, inclusive size thresholds, issue collection, checked uint64 aggregation, symlink avoidance, and a Windows reparse-point check in source. Iterator-advancement errors now fail closed; a POSIX permission-denied regression test covers that path.
- Deterministic planner and scanner test executables registered in the root CMake project.

## Verification evidence and limitations
- Prior scanner GCC 14.2 Release, Clang 17 Release and GCC Debug ASan+UBSan results came from a standalone harness, not a clean build of the exact full repository snapshot.
- A clean full-root CMake build and both CTest targets pass on Ubuntu/GCC 15.2.0, Ubuntu/Clang 21.1.8 and Windows/MSVC 19.52.37029.0 (2/2 tests per job).
- GitHub Actions now separates repository-integrity checks from the C++ matrix; the C++ matrix skips documentation-only changes and remains active for build/source/test changes.
- Measured clean-build steps: Linux configure 1.4–2.6 s, compile 3.0–3.7 s, CTest 0.5–0.8 s; Windows/MSVC configure 11.5 s, compile 10.4 s, CTest 0.9 s. No compiler cache is enabled because the current compile workload is too small to justify cache restore/save complexity.
- CI compilation is not Windows 10/11 runtime evidence. Win32 reparse-point behavior, Windows ACL denial, deterministic entry-status/file-disappearance injection, and concurrent tree mutation remain unverified.
- No real copy, cancellation, hashes, device discovery, physical-device benchmark, GUI, Explorer extension or installer has been verified. See issue #1.

## Current development priority
Main product track: issue #2 — implement the first safe end-to-end CopyJob and minimal CLI.
- Safe temporary-file write and final publication.
- Never overwrite existing destinations by default.
- Directory-tree copy, bounded resources, cancellation and per-file outcomes.
- Automated correctness/failure tests and a minimal CLI.

Parallel QA track: issue #1 — exact-root build evidence and deterministic scanner error/race coverage. This track should not block independent CopyJob work unless a demonstrated scanner defect directly affects the chosen traversal path.

## Not implemented
Real file copying, CopyJob, CLI/GUI, cancellation, integrity verification of actual copies, device discovery, Explorer integration, installer and physical benchmarks.

## Licensing
Project licence remains unselected. No LICENSE file or MIT claim. No FastCopy source imported.
