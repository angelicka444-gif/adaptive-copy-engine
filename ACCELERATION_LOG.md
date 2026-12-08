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


## Live audit — 2026-12-08 15:54 Asia/Yekaterinburg

### Repository state and ownership boundary

- Rechecked default branch immediately before this documentation-only change: `main` HEAD `69ab72df75c95e75177aa4a2c91fbcba25e752a0`.
- Open pull requests: none. Open issues: #1 (scanner iterator/error QA) and #2 (end-to-end CopyJob); neither is taken over by this acceleration track.
- Latest commits are active product/test/documentation increments by the primary executor. Acceleration changes are isolated on `accel/ci-audit-checkpoint-2026-12-08`; no product source, CMake, or workflow file is changed in this audit.
- Repository root and project status confirm the earlier C++ CI is no longer missing. The prior baseline paragraph saying only repository-integrity CI existed is historical and must not be used as current state.

### Current CI inventory and measured durations

- `.github/workflows/cpp-ci.yml`: path-filtered push/PR workflow; 3 independent matrix jobs (Ubuntu/GCC, Ubuntu/Clang, Windows/MSVC); each performs checkout, CMake configure, build (`--parallel 2`), and CTest. Four registered CTest targets are present in root CMake. No third-party dependency restore exists.
- `.github/workflows/repo-integrity.yml`: runs the Python 3.12 project-document validator on every push/PR; it is deliberately separate from the C++ matrix.
- Recent successful C++ matrix wall times, computed from GitHub Actions `run_started_at` to `updated_at`:
  - run 48001889217: 42 s (15:23:52–15:24:34 UTC), success;
  - run 48002293430: 47 s (15:26:49–15:27:36 UTC), success;
  - run 48002606642: 47 s (15:29:09–15:29:56 UTC), success;
  - run 48002864290: 55 s (15:30:57–15:31:52 UTC), success.
- Recent repository-integrity runs: 7–15 s wall time (examples 48002864390 = 7 s; 48003075070 = 7 s). These timings include GitHub scheduling/setup overhead and are not pure compile/test time.
- The latest inspected C++ matrix has three successful jobs (GCC, Clang, MSVC); all include Configure, Build and Run CTest steps. Four test targets are configured in CMake. Exact per-step durations are not exposed by the available job-summary response, so configure/build/CTest split is not claimed.
- One failed C++ run 48000999734 remains visible in history; subsequent runs passed after test placement correction. Do not erase or hide it.

### Optimization decision

No compiler/dependency cache was introduced. Current project has no external package restore and small source/test footprint; measured end-to-end matrix is only 42–55 s. A cache action adds key management, restore/save work and stale-cache risk without evidence that compilation dominates. Caching the entire CMake build directory would weaken reproducibility. Revisit compiler-cache (ccache/sccache) only after recording clean-vs-warm compile timings from a stable workload.

Already-measured effective optimization remains path filtering: documentation-only changes skip the three-job C++ matrix while the repository-integrity check still runs (see earlier CI efficiency section). No further time reduction is claimed in this run.

### Checkpoint protocol (operational form)

1. Read `AGENTS.md`, `CURRENT_STATE.md`, this checkpoint, and only the workflow or source files needed for the next task.
2. Before edits record UTC time, branch, exact HEAD SHA, open PRs/issues, and working-tree state (GitHub branch snapshot is the available proxy when no local checkout exists).
3. Claim one bounded task with an observable acceptance condition. Respect ownership: acceleration may touch workflow/process tooling/docs only; product executor owns planner/scanner/CopyJob/CLI/GUI and product QA.
4. Work on a branch based on the observed HEAD. Never write to `main`, force-push, or overwrite a path whose SHA changed since it was read.
5. Run the smallest relevant validation; distinguish configure, build, CTest, docs validation, and physical Windows runtime evidence.
6. Re-check main HEAD and the complete diff before PR creation. If main advanced, do not silently rebase or overwrite; rebase/restart from the new HEAD in a later run.
7. Update `ACCELERATION_LOG.md` and `PROJECT_STATUS.md` with exact facts, test results, commit/PR links, and one next executable action. Do not alter product completion claims.
8. Stop after a verified deliverable or a concrete blocker; no speculative cache or duplicate QA.

### Automation runtime evidence

- Historical automation durations already recorded above remain the only validated samples in the repository: acceleration 130.39 s (2026-12-07) and 310.27 s (2026-12-06); primary development 287.91 s (2026-12-07).
- This run's automation start/completion pair is not exposed to this task's tools at the time of this audit. No duration is inferred from the GitHub API calls. The primary automation's latest history is likewise not available in a sufficiently complete form in this run.
- GitHub Actions durations above are independent CI measurements, not agent-runtime measurements.

### Next executable action

Observe the next stable C++ matrix run and collect job/step-level timing if GitHub exposes it; only then decide whether compiler caching or test partitioning has a measurable payoff.
