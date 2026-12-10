# Project status

**Status:** legacy C++17 prototype undergoing owner-mandated migration to pure Rust; Rust port is not yet verified. Not release-ready. **Branch:** main. **Refreshed:** 2026-12-10.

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


## Rust migration increment — 2026-12-10

- Фактический main HEAD перед работой: `72cd6e3660f49b25f9bab68b7d39787e06be8dec` (последний commit search; docs/RUST_MIGRATION.md и старый CURRENT_STATE содержали устаревшие SHA). Issues #1, #2 и #17 открыты; PR #18 уже merged.
- Создана ветка `rust/strategy-planner-foundation` строго от указанного main HEAD. PR #19: https://github.com/angelicka444-gif/adaptive-copy-engine/pull/19 (draft, не вливать до review/CI).
- Добавлены Cargo crate `Cargo.toml`, `src/lib.rs`, Rust StrategyPlanner `src/strategy.rs` и `.github/workflows/rust-ci.yml` (stable Rust, Linux + Windows, fmt/Clippy/tests/release). В коде `#![forbid(unsafe_code)]`, внешних crate-зависимостей нет. Legacy C++ не изменён.
- Commits: Cargo `88434fa569a74ea7c7e8f135b861a33bf5104cc4`; lib `91da268ae61437feac78e7cab976cedaae167a0d`; planner `247f823cbdedddd458e0dd87e7cd9e2b6931fb0f`; CI `3fe2e2cb3516ba70480c661b5005c93ea976520c`; rustfmt correction `dba19c4ee9a7391a19f170b85d1da7a404db578f`.
- Rust CI run `48470891327` выявил FAIL на Ubuntu в `cargo fmt --all -- --check`; первопричина — неотформатированный вручную записанный Rust-файл. Получен точный rustfmt diff из job log и применён к `src/strategy.rs` на ветке. Повторный Rust CI для исправленного HEAD на момент checkpoint ещё не получен; compile/Clippy/tests/release пока НЕ подтверждены. Windows job первого запуска оставался in_progress на последней проверке.
- Repository integrity run `48470891318` был in_progress после успешного шага валидации required docs. Legacy C++ workflow `48470891269` также in_progress; он не является Rust validation.
- Следующий шаг: получить новый PR workflow run после commit `dba19c4...`; если CI красный — исправить по реальным логам. Не сливать PR и не считать StrategyPlanner port verified до fmt, Clippy, tests и release PASS на Linux и Windows. Затем перенести Scanner на Rust с deterministic failure seams; CopyJob/TOCTOU остаётся главным продуктовым блокером.


## Rust CI result — 2026-12-10

- Исправление форматирования src/strategy.rs прошло обязательный Rust CI: run 48470957524 на code HEAD dba19c4ee9a7391a19f170b85d1da7a404db578f.
- Stable toolchain: rustc 1.100.1 (20ddd0171).
- Ubuntu hosted runner: cargo fmt --all -- --check PASS; cargo clippy --all-targets --all-features -- -D warnings PASS; cargo test --all-targets PASS (13/13); cargo build --release PASS.
- Windows hosted runner (MSVC target): те же четыре команды PASS, cargo test --all-targets = 13/13.
- Repository integrity run 48470957518 = success. Первый Rust CI run 48470891327 остался зафиксирован как failed из-за formatting; после применения точного rustfmt diff повторный run зелёный.
- Это подтверждает planner crate на hosted Linux/Windows runners, но не реальный runtime QA на Windows 11/10. PR #19 остаётся draft и не слит. Остальные Rust модули ещё отсутствуют.
