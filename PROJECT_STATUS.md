# Project status

**Status:** early C++17 prototype; not release-ready. **Branch:** main. **Refreshed:** 2026-12-08.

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


## Acceleration audit — 2026-12-08

The current C++ CI is active: path-filtered GCC, Clang and MSVC matrix; CMake configure/build plus CTest (four targets). The separate repository-integrity workflow validates project docs. Recent successful C++ matrix wall times: 42, 47, 47 and 55 seconds; documentation-integrity examples: 7 seconds. These include runner overhead, not isolated compiler timings. No compiler cache was added because there are no dependency restores and no evidence that cache overhead would pay off. See `ACCELERATION_LOG.md` for run IDs, ownership boundaries, checkpoint protocol and limitations.

Current verified main HEAD at audit start: `69ab72df75c95e75177aa4a2c91fbcba25e752a0`. Open work remains issue #2 (CopyJob) and issue #1 (scanner QA); acceleration does not own either. No product readiness claim is changed.
