# Project status

**Status:** early C++17 prototype; not release-ready. **Repository:** https://github.com/angelicka444-gif/adaptive-copy-engine. **Branch:** main. **Status refreshed:** 2026-12-08.

## Implemented
- Portable StrategyPlanner with bounded queue/buffer planning.
- Workload scanner: recursive/nonrecursive regular-file enumeration, inclusive size thresholds, issue collection, checked uint64 aggregation, symlink avoidance, and a Windows reparse-point check in source.
- Deterministic planner and scanner test executables registered in the root CMake project.

## Verification evidence and limitations
- Prior scanner GCC 14.2 Release, Clang 17 Release and GCC Debug ASan+UBSan results came from a standalone harness, not a clean build of the exact full repository snapshot.
- A clean full-root build of the current repository snapshot remains unconfirmed.
- GitHub Actions Repository integrity checks documentation; they are not compiler/test evidence.
- No Windows/MSVC compilation, Windows 10/11 execution, reparse-point runtime test, real copy, cancellation, hashes, device discovery, physical-device benchmark, GUI, Explorer extension or installer has been verified.
- Scanner ACL-denied, disappearing-entry and iterator-increment-error cases lack deterministic coverage. See issue #1.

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
