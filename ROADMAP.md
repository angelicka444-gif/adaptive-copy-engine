# Дорожная карта ACE — продуктовый маршрут

Цель: законченный Windows-продукт публичного релизного качества. Главный принцип — вертикальные рабочие срезы с проверкой безопасности данных; документация фиксирует только подтверждённое.

## Этап 0 — собираемая база
- [x] Root CMake configure/build/CTest на GCC, Clang и MSVC в GitHub Actions.
- [x] Отдельные workflow для C++ CI и repository integrity.
- [x] Ограничить память диагностик Workload Scanner; CLI не удерживает пути всех ошибок предварительного сканирования.
- [ ] Issue #1: детерминированные scanner status/disappearance tests, Windows ACL/reparse runtime и concurrent mutation.

## Этап 1 — CopyJob и CLI
- [x] Однофайловое копирование через bounded buffer.
- [x] Временный файл рядом с target, flush/fsync, атомарная публикация через hard link без overwrite.
- [x] No-overwrite по умолчанию и явный conflict.
- [x] Отмена однофайловой операции с удалением только активного temp.
- [x] Рекурсивное дерево, пустые каталоги, merge в существующую папку.
- [x] Per-file outcomes и issue callbacks без неограниченного накопления отчёта в RAM.
- [x] Отмена дерева: опубликованные файлы сохраняются и остаются в отчёте; дальнейший обход прекращается.
- [x] Максимальная глубина обхода и отказ от symlink/reparse point в существующих компонентах source path и destination parent; не следовать ссылкам в обходе.
- [ ] Закрыть TOCTOU между проверкой компонентов пути и открытием/созданием объектов через handle-based Win32/POSIX APIs.
- [x] CLI для файла и каталога, StrategyPlanner buffer selection, meaningful exit codes и интеграционный smoke test.
- [ ] Тесты ошибок записи/чтения, нехватки места, sharing violation, изменения/исчезновения источника и конкурентных изменений дерева.
- [ ] Усилить TOCTOU-политику и проверку целостности; size/mtime recheck не считать snapshot-гарантией.
- [ ] Проверить поведение hard-link publication на файловых системах без поддержки hard links; сохранить fail-closed.

## Этап 2 — Windows runtime и надёжность
- [ ] Windows 11 latest public GA + cumulative updates: build/runtime, Unicode, long paths, permissions, locks, reparse points, integrity.
- [ ] Windows 10 22H2 x64: build/runtime, фиксировать edition/build/KB/ESU.
- [ ] Детализировать Windows error mapping и тесты отказов.
- [ ] Проверить метаданные, ACL, timestamps, alternate data streams и политику их сохранения.
- [ ] Hash verification и отчёт о целостности.

## Этап 3 — GUI и интеграция
- [ ] GUI: выбор источника/назначения, очередь задач, прогресс, отмена, отчёт, конфликты и ошибки.
- [ ] Explorer integration только документированными Shell API; без глобальных hooks/injection.
- [ ] Не обещать универсальный Ctrl+V/undo без тестов.

## Этап 4 — измерения и релиз
- [ ] Физические воспроизводимые benchmarks на HDD/SATA SSD/NVMe и разных file mixes.
- [ ] Адаптация параметров по наблюдаемой производительности; не заявлять выигрыш до измерений.
- [ ] Installer, подпись при наличии подходящей инфраструктуры, upgrade/uninstall tests.
- [ ] Лицензионное решение владельца/юридическая проверка; до этого LICENSE не добавлять.
- [ ] Release checklist, документация, threat model, поддерживаемые конфигурации и известные ограничения.

## Правила
Не объявлять платформу поддерживаемой без реальных runtime tests. Не публиковать частично записанный файл. Не перезаписывать существующее назначение по умолчанию. Не следовать symlink/reparse points без отдельно доказанной безопасной политики. Не копировать код FastCopy.


## Checkpoint 2026-12-09
- Current main HEAD: `69ab72df75c95e75177aa4a2c91fbcba25e752a0`.
- No roadmap milestone is newly marked complete in this checkpoint: the exact HEAD was not locally buildable in this execution because DNS resolution for github.com failed, and no C++ matrix run was found for this SHA.
- Immediate engineering gate before broader feature work: handle-based path safety and deterministic I/O fault injection for CopyJob. Keep Windows 10/11 runtime support unchecked until actual OS runtime tests.


## Новый обязательный этап — Rust-only migration (решение владельца от 2026-12-09)

Все прежние C++/CMake milestones считаются историческими планами/доказательствами legacy реализации и не разрешают дальнейшую разработку на C++. Новый целевой путь:

1. **Инвентаризация и спецификация паритета:** зафиксировать публичное поведение StrategyPlanner, Scanner, CopyOneFile, CopyDirectoryTree, cancellation, outcomes и CLI по текущим исходникам/тестам.
2. **Cargo foundation:** [x] создан минимальный crate; Linux/Windows stable CI с fmt, Clippy, tests и release build прошёл в PR #19. Cargo пока сосуществует с legacy CMake до parity.
3. **Rust StrategyPlanner и Scanner:** StrategyPlanner [x] перенесён и проверен (13 тестов); Scanner [ ] следующий.
4. **Rust CopyJob:** перенести однофайловое и рекурсивное копирование, sibling temp, no-overwrite publication, merge, cancellation, callbacks и exit semantics. Закрыть pathname TOCTOU через открытые handles/descriptors; проверить Windows и POSIX реализацию.
5. **Rust CLI и fault injection:** end-to-end сценарии, deterministic read/write/disk-full/cancel/source-mutation tests, точные per-file outcomes.
6. **Rust CI:** stable toolchain; fmt check, clippy с запретом предупреждений, cargo test и release build на Windows MSVC и Linux. Ни один check не заменяет runtime QA.
7. **Удаление legacy:** только после паритета и зелёной Rust CI удалить C++ исходники/заголовки, CMake/CTest, старые C++ test harness и C++ workflow; перенести документационную валидацию на Rust.
8. **Подтверждение:** git tree audit на отсутствие продуктового C++ и исполняемых скриптов на других языках; Windows 11 и Windows 10 22H2 runtime QA; только затем продолжать новые функции/релиз.

До завершения этапа 7 проект явно обозначается как переходный: legacy C++ reference + незавершённый Rust port. Не добавлять новые продуктовые возможности, пока не перенесён и не протестирован соответствующий базовый модуль.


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
