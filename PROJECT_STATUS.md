# Project status

**Status:** legacy C++17 prototype undergoing owner-mandated migration to pure Rust; Rust port is not yet verified. Not release-ready. **Branch:** main. **Refreshed:** 2026-12-09.

## Implemented
- StrategyPlanner and Workload Scanner; scanner diagnostics are capped (default 1024) and CLI disables retention during advisory pre-scan.
- Root CMake targets for strategy, scanner, CopyJob, CLI and four CTest executables.
- CopyOneFile: bounded I/O, exclusive sibling temporary file, flush/commit, source size/time recheck, no-overwrite atomic hard-link publication and active-temp cancellation cleanup.
- CopyDirectoryTree: recursive tree copy, empty directories, merge semantics, no-overwrite per file, streamed per-file results/issues, depth cap and cancellation that preserves already published files.
- CLI supports a file or directory source and uses StrategyPlanner to select a bounded buffer. Exit codes distinguish success, failure/incomplete, conflict, cancellation and usage.
- Symlink/reparse handling rejects linked roots and skips linked entries; Windows reparse detection uses Win32 attributes in addition to symlink_status.

## Verification
- Commit 6c921c03e89d66f5c407b505deba6155e7469891: GitHub Actions C++ matrix run 47991760669 passed root configure/build and all 4 CTest targets on GCC 15.2, Clang 21.1 and MSVC 19.52. Repository integrity run 47991760612 passed.
- A preceding Windows test failure in run 47991550144 exposed an incorrect symlink expectation; code/test were corrected and the subsequent matrix passed.
- Directory symlink, linked source-root, linked destination-root and CopyOneFile symlink-source regressions are included. Runs 48001157241 and 48001315219 passed all four CTest targets on GCC, Clang and MSVC; repository-integrity checks passed. The test conditionally skips symlink creation when OS permissions do not allow it.

## Not release-ready / not verified
No Windows 11 or Windows 10 22H2 physical runtime test, long-path/Unicode matrix, ACL/share-lock/disk-full injection, hash verification, complete metadata/ACL/ADS preservation, pause/resume, GUI, Explorer Shell integration, installer or reproducible physical benchmarks. CI on a Windows runner is not an OS support claim. Hard-link publication may fail closed on unsupported filesystems. Size/mtime recheck is not a snapshot guarantee against all concurrent source mutations.

## Priority
1. Complete issue #2 with fault-path tests and robust source/destination race policy.
2. Continue issue #1 scanner deterministic error/race QA independently.
3. Windows 11/10 runtime matrix, then GUI, Explorer integration, benchmarks, installer and release.


## Scanner diagnostic memory
ScanOptions caps retained issue records at 1024 by default and counts dropped records. The CLI advisory pre-scan retains zero diagnostic paths because it uses only the workload and completeness flag. Commit 9606fecc829c44f9855799880cd30e8822767d69 passed GCC/Clang/MSVC and all four CTest targets (run 48001889217); repository integrity passed (run 48001889244).


## Path component safety
CopyOneFile and CopyDirectoryTree reject existing symlink/reparse components in source paths and destination parents before performing filesystem operations. This is a fail-closed preflight; it does not eliminate races where an ancestor is replaced after validation. Run 48002293430 passed all 4 CTest targets on GCC, Clang and MSVC; repository integrity run 48002293473 passed.


## CopyOneFile failure-path coverage
Tests now cover missing source, missing destination parent (must not be created), directory source rejection and source==destination conflict with source-byte preservation. Run 48002606642 passed all four CTest targets on GCC, Clang and MSVC; repository integrity run 48002606671 passed.


## Checkpoint 2026-12-09
- Verified main HEAD: `69ab72df75c95e75177aa4a2c91fbcba25e752a0`.
- Current HEAD has Repository integrity push run `48003075070` = success; no C++ matrix run for this exact SHA was found in the push-run lookup.
- Local checkout/build was unavailable because DNS resolution for github.com failed. No new build/test result is claimed.
- Main technical risk remains pathname-based TOCTOU around source and destination path operations. The existing preflight is not handle-bound and is not race-free.


## Owner-mandated language pivot — 2026-12-09

Target implementation language is Rust only. Current C++ components and CMake/CTest remain temporary legacy reference material; no new product feature work is to be added in C++. Port StrategyPlanner, Scanner, CopyJob and CLI to stable Rust/Cargo with behavioral parity and stronger handle-based path safety. Then remove C++ sources, CMake/CTest, C++ CI and non-Rust executable scripts. Rust migration is not complete merely because the decision and plan are documented.
