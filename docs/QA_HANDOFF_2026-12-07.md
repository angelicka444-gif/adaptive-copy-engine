# Independent QA handoff — 2026-12-07

## Verified repository state
- Repository: https://github.com/angelicka444-gif/adaptive-copy-engine
- Branch: `main`
- Verified HEAD: `b2e5c5f85703c0cd9903f19c3d62ef1faaf7ada8` (`docs: close scanner increment handoff`)
- The scanner source, header, test, root CMake integration and build report exist on the branch.
- GitHub Actions `Repository integrity` run `47749369408` for this HEAD: completed, conclusion `success`. This is a repository-integrity workflow, not evidence of compilation or runtime tests.
- No local Git checkout could be obtained in this run: `git clone https://github.com/angelicka444-gif/adaptive-copy-engine.git` failed because this execution environment could not resolve github.com. No local build was attempted after that failure.
- Dedicated QA issue: https://github.com/angelicka444-gif/adaptive-copy-engine/issues/1

## Independent code review
Inspected remote contents and blob SHAs for:
- `CMakeLists.txt` — `7727268ec7224a29a39a2613d5436ba1be8a09af`
- `include/adaptive_copy/scanner.hpp` — `8a43d72ed676c05c73d2416aa85f77f037690934`
- `src/scanner.cpp` — `ec855aca7aa190972d0e116894e9c08403f381cd`
- `tests/scanner_tests.cpp` — `21698508d66b2df423c78b8d273d4a75832f9da6`
- `docs/BUILD_REPORT_2026-12-07.md` — `c8eac5bb8ec30eaab363417b016b8d92f1f88852`

### Findings
1. The root CMake project defines two CTest tests: `strategy_planner` and `workload_scanner`. The checked-in report says the previous GCC/Clang/ASan runs used a standalone scanner harness, not a clean build of the exact full remote repository snapshot. Do not promote those results to a root-project build claim.
2. Scanner currently records an iterator increment error, clears the error code, and continues. The actual post-error iterator state and completeness semantics need deterministic validation. This is a concrete risk requiring investigation, not yet a reproduced runtime defect.
3. No deterministic tests currently cover ACL-denied directories, disappearing entries, iterator increment failure, or concurrent tree mutation.
4. Existing test coverage does include ordinary recursive/nonrecursive traversal, exact aggregate counts, inclusive thresholds, invalid thresholds, missing root, accumulator overflow preserving the previous summary, and a Linux directory-symlink cycle when symlink creation is permitted.
5. The Windows branch using `GetFileAttributesW` / `FILE_ATTRIBUTE_REPARSE_POINT` has not been compiled or run on Windows.
6. No real file-copy operation, cancellation/resume, hashes, device discovery, physical storage test, performance benchmark, Shell extension, installer, or Windows 10/11 test exists yet.
7. Project licence remains unselected. Do not add a licence or import FastCopy source without a reviewed compatibility basis.

## Platform release-health check — 2026-12-07
Microsoft's Release Health page currently lists Windows 11 26H2 as the newest GA baseline, build `26300.10075`, update `KB5132057`, revised 2026-11-19. 26H1 is a separate specialized device scope and must not be assumed to be the in-place upgrade baseline for existing 24H2/25H2 PCs. See:
- https://learn.microsoft.com/en-us/windows/release-health/windows11-release-information
- https://learn.microsoft.com/en-us/windows/release-health/status-windows-11-26h2
No ACE test was run on these Windows builds. Windows 10 22H2 remains the compatibility floor; Home/Pro is out of ordinary support since 2025-10-14, and any test must record ESU enrollment/update state.

## Next session — highest priority
Work issue #1 first:
1. Obtain a full checkout of the exact current main HEAD and record `git status`, `git rev-parse HEAD`.
2. Run clean root-level CMake configure/build/CTest with GCC and Clang; record exact compiler/CMake versions and full outputs.
3. Introduce a narrow injectable enumerator/filesystem seam rather than trying to make ACL/race tests depend on host permissions and timing.
4. Deterministically simulate status failure, file disappearance, iterator increment failure and partial traversal; assert `complete=false`, issue path/operation/error retention, and no false-success summary.
5. Decide and document the iterator error recovery policy before implementation. Prefer stopping traversal after iterator advancement failure if continuing cannot be proven safe; preserve already accumulated partial counts but mark incomplete.
6. Add MSVC CI and run Windows tests on latest GA Windows 11 (currently 26H2, exact installed build/KB) and Windows 10 22H2 with ESU state recorded.
7. Only then proceed to cancellation/progress design and CopyJob state machine; do not begin destructive file writes until overwrite/temporary-file/commit/cancel semantics have tests.

## Shell QA gate
Explorer context menu, explicit ACE Paste via documented clipboard APIs, drag/drop Copy vs Move, optional default-engine mode, complete fallback, extension disable/uninstall/restore, bitness, elevation, Explorer restart, Unicode/long paths, cancellation and third-party conflict tests remain entirely unimplemented. Never claim complete integration based only on a context-menu verb. Do not intercept arbitrary Ctrl+V globally or use undocumented hooks/injection. Document Ctrl+Z/undo limitations honestly.

## Publication and release gate
No new code increment was completed in this audit, so no release/tag/binary was produced. Issue #1 records the actionable QA work. Continue publishing every completed meaningful increment to this repository with a distinct non-force commit, tests, updated docs and exact SHA.

## Final publication trail for this audit
- Handoff initial commit: 2dde22c0d908b7eae008a97548f0aebc8545a8de.
- Status correction: de79d9c3b2691649699576ec8df98531d82d1751.
- Test plan: 8efaba2bf7affce671f1550eb32776f0ddcf27f0.
- Changelog: 1a70a8f9a85aaccec853953cb8f6c944d6414e6f.
- TESTING: 89b2a0d9f5fdd5432da54ef283ee40f74e100493.
- Work log: b1267a9b5eb8a306bd6ec4dd07fecd7ddbb6a88d.
- Each was a separate ordinary commit; no force update or history rewrite.
- Final branch tip will be recorded after this handoff refresh.

- Final audited documentation branch tip after all updates: `93f2392b60c02cff21ad378a7a6647b11866aeda` (`docs: append independent QA audit to current state`). No workflow run had appeared for this final docs-only commit at verification time; prior integrity success applies to the pre-audit code HEAD `b2e5c5f85703c0cd9903f19c3d62ef1faaf7ada8`.
