# Текущее состояние ACE

**Последняя актуализация:** 2026-12-11  
**Дата проверки:** 2026-12-11  
**Цель:** ACE v1.0.0 — Windows x64 desktop с GUI, Explorer integration и installer до 2026-12-31.  
**Default branch:** main  
**Последний подтверждённый main commit на момент записи:** a752ec7faa7514018a90aa2d0077bd615160c162  
**Release:** нет. **Продукт не готов.**

## Уже в main
PR #19 (`feat(rust): land verified Rust Planner and Scanner foundation`) слит 2026-12-11:
- Cargo crate `adaptive-copy-engine`, stable Rust, без внешних dependencies.
- `src/lib.rs`, `src/strategy.rs`, `src/scanner.rs`.
- Rust StrategyPlanner, Scanner и Rust CI.
- PR head `591a9d85c3769b0db27f97d6f8facaae752d3cc5`; Rust CI run `48712559985` PASS (Linux 18/18, Windows 17/17); Repository integrity `48712560058` PASS.
- Merge commit: `a752ec7faa7514018a90aa2d0077bd615160c162`.
- Post-merge runs at time of record: Rust CI `48848070442` queued; Repository integrity `48848070357` in progress. Не считать их PASS до завершения.

## Чего в Rust main пока нет
CopyJob, рабочее копирование файлов/каталогов, CLI, GUI, Explorer context menu/clipboard integration, installer, бинарного релиза и GitHub Release.

## Почему GitHub показывал 0% Rust
Rust-коммиты существовали на remote branch `rust/strategy-planner-foundation`, однако PR #19 оставался Draft и не был влит. Статистика языков и последняя активность главной страницы опирались на default branch main, где Rust-файлов не было. PR #19 теперь merged; Rust файлы есть в main. Не путать remote branch commits с merged default branch.

## Следующий critical path
1. Rust CopyJob: safe file + recursive directory copy, bounded streaming, no-overwrite, sibling temp, TOCTOU/reparse, cancellation and deterministic tests.
2. Russian GUI: source/destination, queue, start/cancel, progress, per-file results/errors/conflicts, drag/drop.
3. Explorer: context menu for files/folders and folder-background paste; documented shell integration; no hooks/injection.
4. Installer: Windows x64 per-user Setup EXE, shortcuts, shell registration, clean uninstall and upgrade.
5. Exact CI, Windows x64 release build, Setup EXE + optional ZIP, README/release notes/checksums, tag/Release v1.0.0.

## Known limitations
- Scanner currently uses standard path traversal and `FileType::is_symlink()`; Windows junction/other reparse, handle-bound traversal, race resistance and bounded depth are not proven.
- No Rust CopyJob yet. Do not ship legacy C++ as product implementation.
- Hosted Windows CI does not prove real Windows 10 22H2 or Windows 11 Explorer runtime behavior.
- License not selected; do not invent one. Installer signing certificate not confirmed; do not claim signed installer.
