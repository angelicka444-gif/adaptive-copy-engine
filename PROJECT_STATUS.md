# Project status

**Status:** early C++17 prototype; not release-ready. **Repository:** https://github.com/angelicka444-gif/adaptive-copy-engine. **Branch:** main. **Audit date:** 2026-12-07. **Audited HEAD before this status update:** b2e5c5f85703c0cd9903f19c3d62ef1faaf7ada8.

## Implemented
- Portable StrategyPlanner with bounded queue/buffer planning.
- Workload scanner: recursive/nonrecursive regular-file enumeration, inclusive size thresholds, issue collection, checked uint64 aggregation, symlink avoidance, and a Windows reparse-point check in source.
- Deterministic planner and scanner test executables registered in the root CMake project.

## Verification evidence and limitations
- Prior scanner GCC 14.2 Release, Clang 17 Release and GCC Debug ASan+UBSan results (12 assertions each) came from a standalone harness, not a clean build of the exact full repository snapshot.
- The previous full-root CMake build was not run. This audit could not clone the repository because this execution environment could not resolve github.com; no local build was attempted.
- GitHub Actions Repository integrity run 47749369408 for audited HEAD completed successfully. It is not a compiler/test workflow.
- No Windows/MSVC compilation, Windows 10/11 execution, reparse-point runtime test, real copy, cancellation/resume, hashes, device discovery, physical-device benchmark, GUI, Explorer extension or installer has been verified.
- Scanner ACL-denied, disappearing-entry and iterator-increment-error cases lack deterministic coverage. See issue #1 and docs/QA_HANDOFF_2026-12-07.md.

## Licensing
Project licence remains unselected. No LICENSE file or MIT claim. No FastCopy source imported.

## Next priority
Resolve issue #1: clean full-repository GCC/Clang build, then injectable enumeration seam and deterministic filesystem failure/race tests. Follow with MSVC/Windows CI. Do not implement destructive file writes until CopyJob overwrite, temporary-file commit and cancellation semantics are specified and tested.
