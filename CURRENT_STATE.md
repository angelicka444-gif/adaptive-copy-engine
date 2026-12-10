# Текущее состояние проекта

**Последняя актуализация:** 2026-12-10  
**Версия продукта:** не установлена; релиза нет  
**Репозиторий:** https://github.com/angelicka444-gif/adaptive-copy-engine  
**Ветка:** main  
**Статус:** Rust migration начат в draft PR #19; Cargo foundation и StrategyPlanner прошли Linux/Windows hosted CI (13/13 тестов на каждой платформе). Legacy C++ остаётся временным reference; продукт не готов к Windows-релизу.

## Реализовано
- StrategyPlanner и Workload Scanner с ограничением retained diagnostics (default cap 1024) и счётчиком отброшенных записей; CLI использует zero-retention для advisory pre-scan.
- Root CMake: библиотеки planner/scanner/copy, CLI и четыре CTest target.
- CopyOneFile: bounded buffer до 8 MiB; эксклюзивный sibling temp; flush + _commit/fsync; повторная проверка размера/mtime источника; публикация hard link без замены существующего target; отмена удаляет только активный temp.
- CopyDirectoryTree: рекурсивное копирование дерева, создание пустых каталогов, merge в существующую папку, no-overwrite, per-file callback outcomes и streaming issue callback; отмена оставляет опубликованные файлы и останавливает обход; ограничение глубины; отказ от symlink/reparse point во всех существующих компонентах source path и destination parent, запрет destination внутри source.
- Необычные элементы дерева (symlink/reparse point, не-regular entry) не копируются как обычные файлы. Windows directory reparse points отмечаются issue. Проверка компонентов пути до canonicalization закрывает очевидные symlink-ancestor обходы (race между проверкой и использованием всё ещё требует handle-based защиты).
- ace_cli copy <source-file-or-directory> <destination>: StrategyPlanner задаёт ограниченный размер буфера; CLI печатает результаты/сводку и возвращает коды 0 success, 1 failure/incomplete, 2 conflict, 3 cancellation, 64 usage.

## Проверки и доказательства
- Текущий HEAD: 9606fecc829c44f9855799880cd30e8822767d69; bounded scanner diagnostics и zero-retention CLI pre-scan прошли полный CI.
- GitHub Actions run 48001889217: GCC 15.2, Clang 21.1 и MSVC 19.52; root configure/build и 4/4 CTest прошли на всех трёх job после bounded diagnostics. Repository integrity run 48001889244 прошёл.
- Symlink tests: runs 48001157241 и 48001315219 прошли на GCC/Clang/MSVC, все 4 CTest; repository integrity также PASS.
- Предыдущий run 47991550144 был красным на Windows из-за несовпадения ожидания symlink test; исправлены Windows detection и корректная per-file skipped outcome. Не скрывать этот отрицательный запуск.
- Дополнительный CI run 48000999734 выявил compile error в новом тестовом коде: блок directory/root symlink был вставлен до объявления тестовых fixtures. Исправление перенесло блок в конец сценария; повторная проверка ожидается.
- MSVC CI подтверждает компиляцию/тесты на hosted Windows runner, но не реальный runtime QA на Windows 11 и Windows 10 22H2 у пользователей.

## Известные ограничения / не доказано
- Hard-link publication может быть недоступна на некоторых файловых системах или политиках; ACE fail-closed, без небезопасного rename fallback.
- Нет гарантии защиты от всех TOCTOU/source mutation races: size/mtime recheck не является snapshot источника.
- Не подтверждены long paths, Unicode edge cases на Windows, ACL/share-lock/disk-full runtime, Windows reparse-point matrix на реальных ОС, concurrent tree mutation.
- Нет hash verification, сохранения всех метаданных/ACL/ADS, pause/resume, GUI, Explorer integration, installer, физического benchmark.
- Scanner deterministic entry-status/disappearance injection и Windows ACL runtime QA остаются открытыми в issue #1.

## Следующие шаги
1. Устранить pathname TOCTOU в CopyJob посредством handle-based открытия/публикации и добавить fault-injection seam для read/write/disk-full/cancel.
2. Устранить выявленные race/security gaps, добавить детерминированные fault-injection тесты.
3. Реализовать целостность (hash/verify), метаданные и реальную Windows runtime QA.
4. GUI, затем документированная Explorer Shell integration, installer и релизные критерии.

## Ограничения проекта
- Не заявлять Windows support до реальных runtime tests на Windows 11 latest GA и Windows 10 22H2 x64 с фиксацией edition/build/KB/ESU.
- Не заявлять преимущество скорости без воспроизводимых физических benchmarks.
- Лицензия не выбрана; LICENSE не добавлять.
- Не копировать код FastCopy.


## Checkpoint 2026-12-09
- Проверен branch `main`: HEAD `69ab72df75c95e75177aa4a2c91fbcba25e752a0`; родитель `7c28aaa9712762727c366adfdd3bed9eb36efcdb`. Рабочее дерево недоступно как локальный checkout в этой среде.
- Issues #1 и #2 открыты. #2 остаётся главным треком; #1 не блокирует независимые изменения.
- Последний push workflow, доступный для этого HEAD: только Repository integrity run `48003075070` (success). C++ matrix run для этого HEAD в push-событиях не найден; ранее подтверждённые matrix результаты относятся к другим SHA и не переносятся автоматически на текущий HEAD.
- `git clone --depth 1 https://github.com/angelicka444-gif/adaptive-copy-engine.git /tmp/ace-work` в этой среде завершился ошибкой DNS `Could not resolve host: github.com`; поэтому clean build/CTest текущего точного HEAD здесь не запускались.
- Source review подтвердил незакрытый TOCTOU: проверка компонентов пути и последующие `ifstream`/filesystem path операции не привязаны к одному открытому handle. Size/mtime recheck не является snapshot-гарантией. Не выдавать это за исправленное.
- Следующий безопасный шаг: локальный доступный checkout/CI на новом code commit, затем handle-based file open (Windows и POSIX отдельно), deterministic fault injection и полный C++ matrix.


## Архитектурное решение 2026-12-09: Rust-only

Владелец утвердил переход на чистый Rust без C++ и других языков реализации. Текущие C++ файлы, CMake и CTest — временный reference для восстановления поведения и тестовых требований, а не целевая архитектура. До завершения миграции не добавлять новые возможности в C++.

Следующий этап — инвентаризация контрактов и тестов, затем Cargo foundation и перенос StrategyPlanner/Scanner/CopyJob/CLI. Главный известный security gap — pathname TOCTOU; Rust реализация должна закрыть его через handle-/descriptor-based операции, а не механически воспроизводить текущие path-based вызовы.

Переходная стадия не считается Rust implementation. C++ CI оставить только как временный legacy baseline до подтверждения Rust parity; затем удалить весь C++/CMake/CTest стек и non-Rust executable project tooling. Конфигурационные TOML/YAML и Markdown документация остаются форматами проекта, а не языками реализации.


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
