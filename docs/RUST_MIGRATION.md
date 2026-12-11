# ACE Rust-only migration

**Decision:** owner-approved on 2026-12-09 (DECISIONS.md D-012).  
**Current baseline:** main HEAD 72cd6e3660f49b25f9bab68b7d39787e06be8dec.  
**Status:** migration planned; no Rust port is claimed as implemented.

## Goal

Move all executable ACE product and developer-tool implementation to stable Rust. The final project must not retain C++ product code, C++ FFI, CMake/CTest, Python validation tools, or shell/JavaScript utilities. Configuration and documentation formats (Cargo TOML, GitHub Actions YAML, Markdown) remain allowed.

## Legacy baseline to preserve

The C++ implementation is a temporary behavioral reference. Port its observable contracts and tests, not its implementation details:

- StrategyPlanner: bounded strategy selection and conservative behavior when device identity is unknown.
- Workload Scanner: file counts/bytes, size buckets, overflow handling, capped diagnostics, completeness/error reporting, and explicit symlink/reparse policy.
- CopyOneFile: bounded buffers, exclusive sibling temp, flush/sync, no-overwrite publication, conflict semantics, source mutation handling, cancellation cleanup.
- CopyDirectoryTree: recursive traversal, empty directories, merge semantics, per-file outcomes/issues, depth/resource limits, cancellation preserving completed files.
- CLI: copy <source> <destination> and meaningful exit codes.
- Existing regression scenarios from the four CTest targets, including path spaces, large files, conflicts, symlink/reparse cases and failure behavior.

## Migration sequence

1. **Contract inventory:** read actual legacy source/tests; produce a behavior-to-Rust test matrix. Distinguish proven behavior from unverified assumptions. Do not spend a run re-documenting already known facts.
2. **Cargo foundation:** select a minimal workspace/crate layout, stable toolchain, formatting/lint policy and Windows/Linux CI. Prefer standard library; justify each dependency by safety, maintenance, licensing and Windows support.
3. **Planner and scanner:** port public types and algorithms. Preserve bounded memory, overflow-safe arithmetic and fail-closed traversal. Add deterministic filesystem seams for status/disappearance/iterator errors.
4. **Copy core:** port single-file and tree operations. Use handle-/descriptor-bound operations for source and destination; pathname preflight alone is not sufficient. Minimize and document unsafe; do not follow symlinks/reparse points unintentionally. Preserve no-overwrite and atomic-publication guarantees or document a verified platform-specific implementation.
5. **CLI and fault tests:** port CLI; add deterministic read/write failure, disk-full, cancellation during stream, source mutation, destination race and partial-tree outcome tests.
6. **Rust CI:** run cargo fmt --all -- --check, cargo clippy --workspace --all-targets --all-features -- -D warnings, cargo test --workspace --all-targets, and release builds on Windows MSVC and Linux. Add cross-compilation only as supplemental evidence.
7. **Legacy removal:** after feature parity and CI pass, delete C++ source/header files, CMake/CTest configuration and test harnesses, the C++ workflow, and non-Rust executable project tools. Replace documentation validation with Rust tooling or remove it if unnecessary.
8. **Final audit:** repository-wide search confirms no C++ implementation, C++ FFI, Python/JS/shell project scripts or CMake remain. Validate Windows 11 and Windows 10 22H2 runtime behavior before claiming support.

## Rules during transition

- Do not add product functionality to C++.
- Do not create a permanent dual-language architecture.
- Do not delete the legacy implementation before Rust parity tests exist.
- Do not weaken or remove legacy acceptance tests simply to make the Rust port pass.
- Keep the C++ CI only as a temporary reference check until the Rust checks cover the same behavior; then remove it.
- A documentation-only checkpoint is not migration progress. Each substantive run should produce Rust code/tests or a verified blocker that is actually resolved.
- Keep the migration in focused commits/PRs; do not make a giant unreviewable rewrite.
- Never claim Rust implementation, test coverage or Windows support before the files and successful runs exist.

## Definition of done

- All product implementation, tests and executable project tooling are Rust.
- Cargo is the only project build/test system.
- Planner, scanner, CopyJob and CLI behavior is covered by Rust tests.
- Known path-race issues are addressed using handle-/descriptor-based operations and tested.
- Windows MSVC CI and Linux CI pass; Windows 11 and Windows 10 22H2 runtime validation is recorded.
- C++ sources/headers, CMake/CTest and C++ workflow have been removed.
- Documentation accurately describes the final Rust architecture and dependencies.


## Rust CI result — 2026-12-10

- Исправление форматирования src/strategy.rs прошло обязательный Rust CI: run 48470957524 на code HEAD dba19c4ee9a7391a19f170b85d1da7a404db578f.
- Stable toolchain: rustc 1.100.1 (20ddd0171).
- Ubuntu hosted runner: cargo fmt --all -- --check PASS; cargo clippy --all-targets --all-features -- -D warnings PASS; cargo test --all-targets PASS (13/13); cargo build --release PASS.
- Windows hosted runner (MSVC target): те же четыре команды PASS, cargo test --all-targets = 13/13.
- Repository integrity run 48470957518 = success. Первый Rust CI run 48470891327 остался зафиксирован как failed из-за formatting; после применения точного rustfmt diff повторный run зелёный.
- Это подтверждает planner crate на hosted Linux/Windows runners, но не реальный runtime QA на Windows 11/10. PR #19 остаётся draft и не слит. Остальные Rust модули ещё отсутствуют.


## Owner override — desktop v1.0 deadline 2026-12-31 (2026-12-11)
Earlier staged migration text remains useful technically, but deferral of GUI, Explorer integration and installer is superseded. These three are mandatory for v1.0.0 together with safe Rust CopyJob.
- Cargo/Planner/Scanner foundation merged to main at a752ec7faa7514018a90aa2d0077bd615160c162 after exact-head Linux/Windows CI passed.
- Next: Rust CopyJob and safety tests; then GUI, Explorer context actions/clipboard paste, per-user setup/uninstall, release packaging.
- Every productive iteration must be committed to GitHub and shown in an updated PR immediately. Merge completed green vertical slices; do not leave stable increments in Draft.
- No CLI-only release. GUI + Explorer + installer are within the v1.0 deadline. Optional polish may be deferred, not these required features.
