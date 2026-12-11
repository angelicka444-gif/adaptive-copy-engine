# ACE Acceleration Log

This file records process improvements and measured execution evidence. It does not report product features as complete and does not replace the product work log.

## Baseline — 2026-12-08

Repository: `angelicka444-gif/adaptive-copy-engine`
Branch observed: `main`
Observed HEAD: `7f649d4fd73017b06dab4eb18a1f616f3a4d3355` (workflow run #68; queued at observation time)

### CI evidence

The only workflow currently present is `.github/workflows/repo-integrity.yml` ("Repository integrity"). It runs on pushes and pull requests to `main`, plus manual dispatch. Its sole job checks out the repository, sets up Python 3.12, and runs:

```sh
python tools/validate_project_docs.py
```

It does not configure CMake, compile C++, or run CTest. Therefore a green result is documentation-integrity evidence only, not build or test evidence.

Measured recent run durations from GitHub Actions:
- Run #67: 2026-12-07 10:50:56–10:51:07 UTC, 11 seconds end-to-end; job #67 took 7 seconds (10:51:00–10:51:07 UTC).
- Run #66: 8 seconds end-to-end (10:50:48–10:50:56 UTC).
- Run #65: 8 seconds end-to-end (10:50:46–10:50:54 UTC).
- Run #64: 9 seconds end-to-end (10:50:37–10:50:46 UTC).

These are short documentation checks, not measurements of C++ build/test duration. A burst of sequential push-triggered runs (#49–#67) occurred within a few minutes on 2026-12-07; this is evidence of repeated workflow invocations, but not enough to conclude that commits should be squashed or that the runs were avoidable.

## Findings and safe next actions

1. The clearest CI gap is absence of a real root CMake build/CTest workflow. Do not silently fold this into the documentation workflow or claim it is covered by the current green badge.
2. The current product plan already has a separate scanner QA issue (#1) and a primary CopyJob issue (#2). This acceleration track must not duplicate scanner QA or modify product implementation. Any C++ CI change should be coordinated with the existing QA work so it supplies build evidence without creating a competing QA effort.
3. No dependency installation or third-party package restore is currently visible in the root CMake configuration. Do not add a compiler/dependency cache speculatively; measure clean build time first. Caching a generated build directory can conceal stale configuration and is not justified by the present evidence.
4. The documentation-only workflow is already very fast (8–11 seconds in the sampled runs). Optimizing it is not a meaningful current bottleneck. Prioritize adding missing build/test evidence over shaving seconds from this check.

## Compact checkpoint protocol for subsequent agent runs

At the start of each run, append or update a single checkpoint with:
- observed UTC timestamp, branch, exact HEAD SHA, and clean/dirty working-tree state;
- active issue/PR and its acceptance criteria;
- exact files changed in the current run and files intentionally left untouched;
- last successful configure/build/test commands and their actual results (or explicitly "not run");
- one next executable action, not a broad list of ideas.

Before committing:
- re-check branch and HEAD to detect concurrent work;
- inspect the complete diff and ensure no product-source files were changed by the acceleration track;
- run only the checks relevant to the process/documentation change;
- record actual results and commit SHA after the commit exists.

On resumption, read this checkpoint and the current GitHub state first. Re-read project documents only when the active task requires them. Never treat a previous run's unverified plan as completed work.

## Measurement policy

Keep separate measurements for workflow wall time, job duration, CMake configure time, compilation time, CTest time, and useful completed work. Compare like-for-like runs on the same runner class and similar commit contents. Report medians over multiple runs where possible. Do not claim a speedup until an after-change measurement exists.


## Outcome — 2026-12-08

### Completed process improvements

- PR #3 merged: this acceleration baseline and checkpoint protocol are now in main.
- PR #4 merged: `.github/workflows/cpp-ci.yml` now builds the actual root CMake project and runs CTest on Ubuntu/GCC, Ubuntu/Clang and Windows/MSVC.
- PR #5 merged: documentation validator now validates the current ISO date instead of requiring the original bootstrap date. The previous failure was a stale hard-coded check, not missing project documentation.
- PR #6 merged: fixed the two cross-toolchain compile blockers found by the new workflow.

### Verified result

- PR CI run #5: PASS — GCC 15.2.0, Clang 21.1.8, MSVC 19.52.37029.0; configure/build/CTest all successful; 2/2 tests on each job.
- Main push run #7: PASS at `05dacd65ab76ae4ada238bb54e27efabb33241db`.
- Documentation checks: main run #77 PASS.
- The initial failed runs are intentionally retained in Actions history; do not describe the first root build as having passed before the compile fixes.

### Remaining next action

The next product step is CopyJob issue #2. The independent scanner QA issue #1 remains open for deterministic iterator/error-path tests. CI compilation is not a substitute for runtime testing on Windows 10/11 hardware.


## CI efficiency — path-filter validation (2026-12-08)

Before the path filter, two documentation-only root-build workflow runs were observed:
- PR run #10 completed in 39 seconds.
- Main push run #9 completed in 42 seconds.

The C++ workflow now triggers only when CMake/build inputs, C++ source/header/test paths, presets or the workflow definition change. The repository-integrity workflow remains responsible for all documentation changes.

Verified by docs-only PR #10 and its merge:
- PR run #84: Repository integrity PASS; no C++ build-and-tests workflow run was created.
- Main push run #85: Repository integrity PASS; no C++ build-and-tests workflow run was created.
- Thus the three-job C++ matrix is skipped for documentation-only PRs and pushes, while documentation validation remains active.

Before the filter, comparable documentation-only runs #9 and #10 each spent 42 and 39 seconds wall-clock respectively in the C++ matrix. The filter avoids those three runner jobs for text-only changes; this is a measured workflow reduction, not a product runtime speedup.


## Scanner QA progress — 2026-12-08

- Issue #1 iterator advancement risk addressed: scanner now records an increment error and stops immediately; it does not clear the error and continue.
- Added a POSIX permission-denied subtree regression test for the iterator error path.
- PR #12 merged; PR CI run #14 and main run #15 passed all three toolchains and both CTest targets.
- Entry-status failure, file disappearance between enumeration and stat, concurrent tree mutation and Windows runtime/ACL/reparse-point tests remain open. Do not mark issue #1 complete.


## Automation execution baseline — 2026-12-08

Recorded task history (UTC):
- ACE acceleration, 2026-12-07: 10:48:45.846969–10:50:56.234780 = **130.39 s**.
- ACE acceleration, 2026-12-06: 10:36:26.428832–10:41:36.701053 = **310.27 s**.
- Main ACE development, 2026-12-07: 04:22:25.177676–04:27:13.083949 = **287.91 s**.
- The current manual `run_now` invocation returned an inline prompt but no recorded start/completion timestamps yet; its duration is therefore **not measured**.

Only two historical acceleration runs and one main-development run were available. These samples are too small to infer a reliable trend or claim that the acceleration prompt shortens runtime. The current session has produced verifiable PR/CI results, but no platform-limit bypass is attempted.

## Free cloud development options — 2026-12-08

- **GitHub Actions:** the repository is public; standard GitHub-hosted runners for public repositories are free and unlimited. The current Ubuntu/GCC, Ubuntu/Clang and Windows/MSVC matrix uses this directly. It is ephemeral CI, not an interactive desktop. Official docs: https://docs.github.com/en/actions/concepts/billing-and-usage and https://docs.github.com/en/actions/how-tos/write-workflows/choose-where-workflows-run/choose-the-runner-for-a-job
- **GitHub Codespaces:** personal GitHub Free accounts include 120 core-hours and 15 GB-month storage. A 2-core codespace consumes 2 core-hours per active hour, so the compute quota corresponds to 60 active hours/month at that size. Codespaces run Linux containers, not Windows; use it for interactive C++ editing/Linux builds and retain Windows/MSVC validation in Actions. Usage stops when the codespace is stopped; idle timeout defaults to 30 minutes. Official docs: https://docs.github.com/en/billing/concepts/product-billing/github-codespaces, https://docs.github.com/en/codespaces/troubleshooting/troubleshooting-included-usage, https://docs.github.com/en/codespaces/about-codespaces/what-are-codespaces
- **github.dev / VS Code for the Web:** free browser editor for quick review/edit/commit, but no compute, terminal or build capability. It cannot replace Codespaces or Actions for C++ compilation. Official docs: https://docs.github.com/en/codespaces/the-githubdev-web-based-editor
- **Ona / Gitpod cloud:** not a viable current option. Ona announced its cloud shutdown for 2026-10-31 and closed new signups; do not recommend it as a new cloud workspace. Source: https://ona.com/stories/ona-core-shutdown
- No external workspace was created and no paid plan, payment method or financial commitment was used.

## Scope correction and handoff

PR #12 changed `src/scanner.cpp` and `tests/scanner_tests.cpp`. That was outside the acceleration automation's permitted scope, which reserves product-source ownership (including scanner) for the main development executor. The change is merged and passes the CI matrix, but it is recorded here as a one-off scope deviation and handoff for the primary executor to review. Future acceleration runs must not modify CopyJob, planner, scanner, CLI or GUI sources; restrict work to CI, build tooling, developer workflow and process documentation.


## CI build-time measurement and cache decision — 2026-12-08

Measured from the successful main push run #15 at commit `26206bfd0b3c142ee72f90824a2371559caba5a2`:

| Toolchain | Configure | Compile | CTest |
|---|---:|---:|---:|
| Ubuntu / GCC 15.2.0 | 1.4 s | 2.95 s | 0.84 s |
| Ubuntu / Clang 21.1.8 | 2.6 s | 3.65 s | 0.50 s |
| Windows / MSVC 19.52.37029.0 | 11.5 s | 10.40 s | 0.85 s |

Decision: do **not** add compiler/CMake build caching yet. The Linux compile is under four seconds and the Windows compile about ten seconds; cache restore/save and cache-key invalidation could cost as much as the work being cached, while a stale build-directory cache risks hiding CMake configuration changes. Re-measure after CopyJob introduces substantially more translation units or external dependencies. Keep clean builds as the source of truth.

The most effective measured CI reduction so far is the path filter: docs-only changes skip all three C++ runner jobs while the repository-integrity workflow still runs. This avoids unnecessary matrix work without weakening source-change coverage.


## Rust migration execution unblock — 2026-12-10

### Verified state

- Observed main HEAD before this documentation-only acceleration change: `72cd6e3660f49b25f9bab68b7d39787e06be8dec`.
- Main executor opened draft PR [#19](https://github.com/angelicka444-gif/adaptive-copy-engine/pull/19), branch `rust/strategy-planner-foundation`, code commit `dba19c4ee9a7391a19f170b85d1da7a404db578f`.
- This is end-to-end evidence that the GitHub API-based branch/contents/commit/PR route can deliver a real Rust code change despite the previously observed shell DNS failure. It is not evidence that shell DNS recovered.
- PR #19 adds a dependency-free stable-Rust Cargo library crate, `#![forbid(unsafe_code)]`, StrategyPlanner and 13 deterministic regression tests. Product work remains owned by the main executor; acceleration did not edit product files.
- Rust CI run [48470957524](https://github.com/angelicka444-gif/adaptive-copy-engine/actions/runs/48470957524) completed successfully on both `ubuntu-latest` and `windows-latest`. Both jobs passed: `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-targets` (13/13 per platform), and `cargo build --release`.
- Repository integrity run [48470957518](https://github.com/angelicka444-gif/adaptive-copy-engine/actions/runs/48470957518) passed. The concurrent legacy C++ workflow run [48470957575](https://github.com/angelicka444-gif/adaptive-copy-engine/actions/runs/48470957575) was cancelled; do not count it as a pass or as completed C++ validation.

### Updated blocker assessment

The practical engineering blocker is no longer absolute: a working path exists using GitHub API writes plus GitHub-hosted CI. The shell-level `git clone` DNS failure remains unresolved and should not be retried repeatedly. The verified path supports editing/committing repository files through API operations and validating with Actions; it does not provide an interactive terminal or local Cargo execution. CI is the build/test executor. GitHub history and branches preserve state between runs.

### Hypothesis and measurement

- Hypothesis: API-based commits + PR + required Actions checks can replace shell clone/build for incremental Rust work.
- Evidence: one real draft PR with Rust source, tests and a green Linux/Windows CI matrix.
- Result: **confirmed for one end-to-end incremental change**, not yet proven for large multi-file changes, complex conflict resolution, or repeated updates to the same PR.
- Wall-clock CI duration: not reliably exposed by the available job-summary response in this run; no duration estimate is claimed. Active agent time and platform runtime are also not measured here.
- Risk: contents API is file-oriented and sequential updates can conflict if the base/head changes. Before each write, re-read target branch HEAD and target blob SHA; use a dedicated branch; never force-update refs; inspect PR diff and rely on required CI.
- Rollback: close the isolated draft PR and delete its branch if the process change proves unsuitable. No main/product file is changed by this entry.

### Next executable step

Continue the main executor's existing PR #19; do not create a parallel Rust implementation or a second CI workflow. On the next acceleration check, verify whether the same API route can support the next incremental Rust module and whether the PR's CI remains green. Only after Cargo code grows should CI job timing/cache effectiveness be measured.


## Follow-up checkpoint — 2026-12-11

### Repository state rechecked through GitHub API

- Latest commit returned by repository commit search for main: `72cd6e3660f49b25f9bab68b7d39787e06be8dec` (2026-12-09 22:53 +05:00). The current `CURRENT_STATE.md` on main still describes the pre-Rust state and is stale relative to this commit and PR #19; do not treat that document as evidence that the Rust branch has merged.
- Open PRs: #19 (main executor, draft Rust foundation) and #20 (this acceleration documentation PR). Both remain open and unmerged.
- Open migration issues: #17 umbrella, #1 scanner behavior migration/QA, #2 CopyJob/CLI migration.
- Main has no `Cargo.toml` and no `.github/workflows/rust-ci.yml`; direct Contents API reads returned 404 for both on main. The Rust manifest and workflow exist on PR #19 branch `rust/strategy-planner-foundation`.
- PR #19 remains the sole product Rust implementation track. No second module/commit was visible in the current branch snapshot; the next component has not yet been demonstrated through the API route.
- Shell DNS recovery was not tested in this run. The previously observed DNS failure remains unresolved, not disproved.

### CI evidence rechecked

- Workflow run `48470957524`: both jobs completed with conclusion `success`; each includes checkout, stable toolchain setup, fmt check, Clippy with warnings denied, Cargo tests and release build. The job summary endpoint exposes step names/conclusions but not timestamps, so duration is **not measurable from this response**.
- Rust tests: 13/13 on Linux and 13/13 on Windows, as recorded by PR #19 validation.
- No cache step exists in the PR workflow; no cache hit/miss measurement exists. Do not add Cargo caching before a baseline of actual Cargo compile time and restore/save overhead is available.
- Current main still retains the legacy C++ workflow. It must remain until Rust parity is established; no migration or deletion was attempted.

### Result and next action

- The API-based workflow is confirmed for one Rust module/PR, not yet confirmed for repeated multi-module development or conflict recovery.
- No acceleration-side product source, workflow or main-branch file was changed. No competing PR was opened.
- Next executable experiment: observe the main executor's next incremental commit on PR #19, verify it updates the same PR branch without stale-SHA overwrite, and verify a fresh Linux + Windows Cargo CI pass. If no new module commit appears, report that the repeatability hypothesis remains untested rather than creating duplicate work.
- No wall-clock duration for this automation invocation, agent active time, or current DNS status is available from the GitHub API evidence; none is inferred.
