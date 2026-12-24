# Тестирование и критерии проверки

## StrategyPlanner execution integration — 2026-12-22 (PR #22)

В PR #22 добавлен batch executor для GUI:
- workload рассчитывается по реально обнаруженным файлам и размерам;
- `StrategyPlanner` задаёт глубину bounded I/O queue, число worker threads и долю общего бюджета буферов на поток;
- файлы из выбранных деревьев выполняются пулом потоков; запись по-прежнему проходит через capability-based CopyJob и атомарную no-overwrite публикацию;
- результат содержит per-file success/error, фактическое число workers и выбранный план.

Добавлены тесты:
- `strategy_plan_drives_worker_count_and_parallel_tree_copy` — копирование вложенного дерева и пустых каталогов через executor, проверка количества результатов и фактического worker count;
- `batch_copy_reports_conflicts_without_overwriting_existing_data` — конфликт назначения отражается как ошибка файла, прежние байты сохраняются;
- `batch_copy_rejects_source_symlinks_and_pre_cancelled_jobs` — отказ от symlink и отмена до запуска.

Команды обязательной проверки на опубликованном HEAD:
`cargo fmt --all -- --check`
`cargo clippy --all-targets --all-features -- -D warnings`
`cargo test --all-targets`
`cargo build --release --bins --target x86_64-pc-windows-msvc`

Статус этих команд — только тот, который подтверждён соответствующим GitHub Actions run. До завершения CI они считаются pending, а не PASS. Windows hosted build не равен runtime-проверке на пользовательской Windows 10/11.

## Общие правила

- Каждый тест должен иметь цель, предварительные условия, точную команду/шаги, окружение и наблюдаемый результат.
- Разделять статический анализ, компиляцию, модульные тесты, интеграционные тесты, системные тесты, стресс-тесты и бенчмарки.
- Указывать, какие проверки запускались автоматически, а какие вручную.
- Не объявлять тест успешным, если он не был запущен или его результат не проверен.
- Не использовать только сравнение скорости: копировщик обязан сохранять корректность результата.
- Для проверки целостности фиксировать алгоритм хэширования, источник/назначение и число файлов/байтов.

## Базовая матрица будущих проверок

| Область | Проверки | Статус |
|---|---|---|
| Основное копирование | Один файл, дерево папок, много мелких и несколько больших файлов | Не восстановлено |
| Имена/пути | Unicode, длинные пути, пробелы, специальные символы | Не восстановлено |
| Перезапись | Существующие файлы, одинаковые/различающиеся файлы, конфликты | Не восстановлено |
| Ошибки | Нет доступа, отключение диска, нехватка места, ошибки чтения/записи | Не восстановлено |
| Отмена/повтор | Отмена во время операции, повторный запуск, частичный результат | Не восстановлено |
| Целостность | Сравнение размера/хэша, чтение после записи, повреждённые данные | Не восстановлено |
| Адаптивность | Выбор стратегии на различных носителях и нагрузках | Не восстановлено |
| Производительность | HDD, SATA SSD, NVMe, USB и сетевые хранилища (если поддерживаются) | Не восстановлено |
| Ресурсы | ОЗУ, ЦП, число потоков, отзывчивость интерфейса | Не восстановлено |
| Совместимость | Все заявленные версии Windows | Не восстановлено |

## Текущие фактические проверки

На момент начальной настройки:
- Проверено существование публичного репозитория и его ветки main.
- Выполнение workflow проверки документации будет подтверждено после первого запуска GitHub Actions.
- Тесты программы ACE не запускались: исходный код пока не импортирован.


## Независимая проверка импорта прототипа — 2026-12-06

- Окружение: Linux container; GCC 14.2.0; CMake Release.
- Команда: cmake -S . -B build-gcc -DCMAKE_BUILD_TYPE=Release && cmake --build build-gcc -j2 && ctest --test-dir build-gcc --output-on-failure && ./build-gcc/ace_strategy_tests.
- Результат для восстановленного локального архива: конфигурация и сборка успешны; CTest 1/1; прямые assertions 15/15.
- Важно: исходники и тесты затем были перенесены в GitHub отдельными API-записями. Точный байтовый snapshot GitHub после этих записей не пересобирался в этой сессии. Следующий QA-run должен получить файлы с GitHub и выполнить clean build именно опубликованного HEAD.
- Область: только переносимый планировщик; тесты не копируют реальные файлы.
- Clang и ASan/UBSan — ранее зафиксированные результаты, не повторялись.
- Windows, Explorer, устройства, сети и производительность не тестировались.


## 2026-12-06 follow-up — strict hard buffer cap

- Added a regression test where `min_buffer_per_io_bytes` is 1 MiB while `max_buffer_budget_bytes` is 512 KiB.
- Expected and observed: returned total budget never exceeds the configured maximum.
- GCC 14.2.0 Release: CMake configure/build passed, CTest 1/1 passed, 16/16 direct assertions passed.
- Clang 17 Release: CMake configure/build passed, CTest 1/1 passed, 16/16 direct assertions passed.
- GCC Debug with AddressSanitizer + UndefinedBehaviorSanitizer: CMake configure/build passed, CTest 1/1 passed, 16/16 direct assertions passed.
- Environment: Linux x86_64 container; these are portable planner tests, not Windows integration or copy-engine tests.


## 2026-12-07 — Scanner module (standalone harness)

- Local source harness: /mnt/data/ace-scanner (temporary working directory; not part of repository).
- GCC 14.2.0 Release: cmake -S . -B build -DCMAKE_BUILD_TYPE=Release && cmake --build build -j2 && ctest --test-dir build --output-on-failure — PASS, CTest 1/1; 12 assertions.
- Clang 17 Release: same commands with -B build-clang -DCMAKE_CXX_COMPILER=clang++ — PASS, CTest 1/1; 12 assertions.
- GCC 14.2.0 Debug ASan+UBSan: -B build-asan -DCMAKE_BUILD_TYPE=Debug -DCMAKE_CXX_FLAGS='-fsanitize=address,undefined -fno-omit-frame-pointer' -DCMAKE_EXE_LINKER_FLAGS='-fsanitize=address,undefined' — PASS, CTest 1/1; 12 assertions.
- Final harness build logs contained no compiler warnings. Symlink-cycle test executed and passed on Linux.
- Scope is the scanner source/test harness only. The repository combined top-level CMake build has not yet been run against the exact remote snapshot; Windows/MSVC and Win32 reparse-point branch are untested.
- Missing-root error path tested. ACL-denied directory and a file disappearing during iteration are not yet deterministically tested.


## Independent QA audit — 2026-12-07
- Audited remote source and test registration at HEAD `b2e5c5f85703c0cd9903f19c3d62ef1faaf7ada8`.
- GitHub Actions Repository integrity run `47749369408`: completed / success. This workflow does not establish that C++ compiled or tests executed.
- Attempted exact-repository checkout: `git clone https://github.com/angelicka444-gif/adaptive-copy-engine.git /tmp/ace-qa`; failed before checkout with `Could not resolve host: github.com`. No local build or CTest run was therefore made in this audit.
- Full root-project clean build remains outstanding. Existing GCC/Clang/ASan scanner results are from the standalone harness documented in `docs/BUILD_REPORT_2026-12-07.md`.
- Source-review-only risk: scanner iterator increment error is recorded, then `ec` is cleared and iteration continues. Add deterministic injected iterator failure before deciding this is safe.
- ACL-denied directory, disappearing-entry race, iterator increment failure, concurrent tree mutation, MSVC, Win32 reparse behavior and all Windows/Shell/device tests remain NOT TESTED.
- Current Windows 11 GA release-health baseline checked 2026-12-07: 26H2 build 26300.10075, KB5132057 (2026-11-19). No ACE Windows run was performed.
- Detailed issue and acceptance criteria: https://github.com/angelicka444-gif/adaptive-copy-engine/issues/1


## 2026-12-08 — Первый полный root CMake CI на трёх toolchain

- Добавлен отдельный workflow `.github/workflows/cpp-ci.yml`: root configure/build и оба CTest target на Ubuntu/GCC, Ubuntu/Clang и Windows/MSVC.
- Проверенный PR run #5: https://github.com/angelicka444-gif/adaptive-copy-engine/actions/runs/47905727879, HEAD `2093cd4e3645d3d9d13a8f13c7821f21535abec2`.
- Проверенный main push run #7: https://github.com/angelicka444-gif/adaptive-copy-engine/actions/runs/47905966335, HEAD `05dacd65ab76ae4ada238bb54e27efabb33241db`.
- Toolchains: GCC 15.2.0; Clang 21.1.8; MSVC 19.52.37029.0.
- Во всех трёх jobs: CMake configure PASS, build PASS, CTest PASS; `strategy_planner` и `workload_scanner` — 2/2 теста на каждом toolchain.
- Первый полный запуск на исходном HEAD выявил две реальные compile-проблемы: несовпадающий тип результата деления `uint64_t` на `16ULL` для `std::min` на LP64 и конфликт локального имени `small` с Windows SDK macro. Исправления вошли в main commit `05dacd65ab76ae4ada238bb54e27efabb33241db`.
- Отдельно устранён устаревший hard-coded date check в `tools/validate_project_docs.py`; Repository integrity run #75 и main run #77 прошли.
- Это подтверждает сборку и модульные тесты на GitHub-hosted runners, но не runtime на пользовательских Windows 10/11 системах, не Win32 reparse-point поведение на реальных деревьях и не Explorer integration.

## Оставшиеся проверки issue #1

- Детерминированные тесты ошибки статуса записи каталога, исчезновения файла между перечислением и `file_size`, ошибки `recursive_directory_iterator::increment` и конкурентного изменения дерева остаются незавершёнными.
- Текущий scanner по-прежнему очищает `ec` после ошибки increment; это требует отдельного fail-closed исправления и теста. До его выполнения issue #1 остаётся открытой.


## 2026-12-08 — Scanner iterator error fail-closed

- Changed `recursive_directory_iterator::increment(ec)` handling: on an advancement error, scanner records `iterate_directory` with the failing path and error, then stops traversal immediately. It no longer clears the error and attempts to continue.
- Added a POSIX regression test that creates a subtree with no permissions (when not running as root), scans its parent and asserts: `complete == false`, an `iterate_directory` issue is retained for the denied directory, and permissions are restored after the test.
- PR CI run #14: https://github.com/angelicka444-gif/adaptive-copy-engine/actions/runs/47908057652 — PASS on GCC 15.2.0, Clang 21.1.8 and MSVC 19.52.37029.0; 2/2 CTest on each.
- Main push run #15: https://github.com/angelicka444-gif/adaptive-copy-engine/actions/runs/47908225392 — PASS.
- The permission-denied case is skipped on Windows and when executed as root; this is not Windows ACL/reparse-point runtime coverage.
- Still not tested deterministically: entry-status failure, file disappearance between enumeration and stat, concurrent tree mutation, Windows ACL denial, Windows 10/11 runtime and Explorer integration.


## 2026-12-08 — CopyOneFile first vertical slice

- Exact commit: `477e37e462f0d4cb1cbd66a8c91d5749bec7cec2`.
- GitHub Actions run: https://github.com/angelicka444-gif/adaptive-copy-engine/actions/runs/47986451494
- Commands executed by CI: `cmake -S . -B build -DCMAKE_BUILD_TYPE=Release` (Linux) / `cmake -S . -B build -A x64` (Windows); `cmake --build build --config Release --parallel 2`; `ctest --test-dir build -C Release --output-on-failure`.
- Ubuntu/GCC and Ubuntu/Clang: configure PASS, build PASS, CTest PASS (3 registered tests: strategy_planner, workload_scanner, copy_job).
- Windows/MSVC: configure PASS; build still running when this checkpoint was written. Do not count as passed until completed and CTest result is available.
- CopyJob test cases: 3 MiB+17 byte payload round-trip, exact byte comparison, existing destination conflict/preservation, pre-cancelled operation publishes no final file, zero buffer rejected.
- Local checkout attempt was unavailable because this execution container could not resolve github.com; no local build is claimed.
- Not yet covered: cancellation during a long write, injected read/write/disk-full errors, source mutation race beyond size/mtime recheck, hard-link unsupported filesystems, metadata preservation, directory tree, Unicode/long paths, Windows 10/11 runtime.


## 2026-12-08 — CopyJob and CLI verification

- Final code commit: `52b571a236e0bbaeaf98d8d18ca6c12ab861642a`.
- GitHub Actions C++ matrix: https://github.com/angelicka444-gif/adaptive-copy-engine/actions/runs/47986769257
- Exact commands: `cmake -S . -B build -DCMAKE_BUILD_TYPE=Release` (Linux) / `cmake -S . -B build -A x64` (Windows); `cmake --build build --config Release --parallel 2`; `ctest --test-dir build -C Release --output-on-failure`.
- GCC 15.2.0: configure/build/CTest PASS; Clang: configure/build/CTest PASS; MSVC: configure/build/CTest PASS.
- Four CTest targets on each toolchain: `strategy_planner`, `workload_scanner`, `copy_job`, `cli_copy_smoke`.
- CopyJob tests verify 3 MiB+17 byte copy and exact bytes, conflict preservation, pre-cancelled copy leaves no final file and no active temp, and zero buffer rejection.
- CLI smoke test verifies copy with spaces in paths, byte equality, and no-overwrite exit code 2.
- Repository integrity workflow passed for the same final code commit.
- This is hosted CI evidence only. It does not establish runtime compatibility on Windows 11/Windows 10 22H2 installations or support on all filesystems.
- Not yet covered: cancellation during a long write, injected read/write/disk-full errors, robust source-handle locking against concurrent mutation/reparse swaps, hard-link unsupported filesystems, metadata preservation, tree copy, Unicode paths, and long-path policy.


## 2026-12-08 — CopyJob tree, CLI and Windows link regression follow-up

Current main code commit before the pending tree-symlink test extension: 6c921c03e89d66f5c407b505deba6155e7469891.

GitHub Actions:
- C++ matrix run 47991760669: Ubuntu/GCC, Ubuntu/Clang and Windows/MSVC all passed configure, build and all 4 CTest targets.
- Repository integrity run 47991760612: PASS.
- Earlier C++ run 47991550144: FAIL on Windows symlink assertion; the test was corrected to assert a per-file skipped result, and Windows reparse detection was updated to combine symlink_status with GetFileAttributesW(FILE_ATTRIBUTE_REPARSE_POINT). The corrected run above is green.

Commands executed by workflow:
- Linux: cmake -S . -B build -DCMAKE_BUILD_TYPE=Release
- Windows: cmake -S . -B build -A x64
- Both: cmake --build build --config Release --parallel 2
- Both: ctest --test-dir build -C Release --output-on-failure

The tree-copy tests cover nested and empty directories, exact copied contents, existing-file preservation/conflict, destination-inside-source rejection, depth limit, cancellation after one completed file, file and directory symlinks, and linked source/destination roots where runner permissions allow symlink creation. Run 48001157241 passed all 4 CTest targets on GCC, Clang and MSVC; run 48001315219 repeated the pass after adding CopyOneFile symlink-source rejection.

CI is hosted-runner evidence only. It is not a Windows 11/Windows 10 22H2 runtime certification. Hard-link support varies by filesystem; the implementation intentionally fails closed if publication is unavailable.


## 2026-12-08 — Regression in added symlink tests (run 48000999734)

- Run: https://github.com/angelicka444-gif/adaptive-copy-engine/actions/runs/48000999734
- GCC and Clang failed during compilation of the new test file because the added symlink test block was inserted before its source/destination fixtures were declared. No test executable ran on those jobs. This was an authoring error in the test patch, not a product-code failure.
- Corrected by moving the test block after fixture setup and fixing newline character literals. Re-run required; no pass is claimed yet.


## 2026-12-08 — Bound scanner diagnostic memory (verified)

- Added ScanOptions::maximum_retained_issues (default 1024) and ScanResult::dropped_issue_count. A scan remains incomplete on every error even when its diagnostic cannot be retained.
- CLI's advisory pre-scan sets maximum_retained_issues=0 because it consumes only the workload and complete flag; this avoids retaining potentially many path/error diagnostics before the actual copy traversal.
- Added a scanner test for zero-retention mode: missing root remains incomplete, issues vector stays empty, dropped count is one.
- Commit 9606fecc829c44f9855799880cd30e8822767d69; run 48001889217 passed root configure/build and all 4 CTest targets on GCC 15.2, Clang 21.1 and MSVC 19.52. Repository integrity run 48001889244 passed.


## 2026-12-08 — Scanner diagnostic cap verification

- Commit 9606fecc829c44f9855799880cd30e8822767d69 added bounded issue retention and CLI zero-retention advisory scanning.
- C++ workflow run 48001889217: GCC, Clang and MSVC all passed configure/build and 4/4 CTest.
- Repository integrity run 48001889244: PASS.


## 2026-12-08 — Reject symlink/reparse ancestors (pending CI)

- CopyOneFile now checks every existing component of the source path and destination parent before opening/creating files.
- CopyDirectoryTree checks existing source path components and destination parent before canonicalization/creation. A symlink or Windows reparse component fails closed.
- Added tests for source and destination ancestor links in both file and tree operations, asserting that no output is published through the alias.
- This is a path-component preflight, not a race-free handle-based guarantee: concurrent replacement between check and use remains a known limitation.
- GCC/Clang/MSVC root build and CTest are pending.


## 2026-12-08 — CopyOneFile failure-path coverage (verified)

- Added tests for missing source, missing destination parent (must not be created), directory source rejection, and source==destination no-overwrite conflict with source-byte preservation.
- Commit dc3dc8b34ad8127ccf5f89cac493f5110c699da3; run 48002606642 passed root configure/build and all 4 CTest targets on GCC 15.2, Clang 21.1 and MSVC 19.52. Repository integrity run 48002606671 passed.


## 2026-12-08 — Directory merge and empty-tree tests (verified)

- Added a test proving destination-only files survive a merge, and an empty source directory produces a valid empty destination.
- Commit 7c28aaa9712762727c366adfdd3bed9eb36efcdb; run 48002864290 passed root configure/build and all 4 CTest targets on GCC 15.2, Clang 21.1 and MSVC 19.52. Repository integrity run 48002864390 passed.


## 2026-12-09 — Проверка актуального main HEAD

- Branch HEAD: `69ab72df75c95e75177aa4a2c91fbcba25e752a0`.
- `fetch_commit_workflow_runs(event=push)` вернул для этого SHA Repository integrity run `48003075070` — `completed/success`; C++ CI matrix run для этого SHA не обнаружен.
- Попытка локального checkout: `git clone --depth 1 https://github.com/angelicka444-gif/adaptive-copy-engine.git /tmp/ace-work` — FAIL до получения исходников: `Could not resolve host: github.com`.
- Следовательно, для точного HEAD `69ab72d` в этой сессии НЕ запускались `cmake -S . -B build ...`, `cmake --build ...` или `ctest`. Никакой новый PASS сборки/тестов не заявляется.
- Hosted GCC/Clang/MSVC результаты, описанные выше, относятся только к SHA и workflow run, явно указанным в соответствующих записях.
- Source-review risk (не runtime failure): CopyJob сначала проверяет pathname-компоненты на symlink/reparse, затем повторно разрешает пути через `ifstream` и filesystem API. Между этими действиями возможна подмена компонента; size/mtime recheck не устраняет TOCTOU и не доказывает неизменность содержимого. Требуется handle-based реализация и отдельные race tests.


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


## Owner v1.0 desktop release acceptance — 2026-12-11
Release target: Windows x64 desktop app by 2026-12-31. Mandatory and currently not yet implemented/verified:
- GUI: launch, source/destination, queue, start/cancel, progress, per-file outcomes, conflicts/errors, summary, Russian localization.
- Drag/drop files and directories into GUI.
- Explorer context menu for files/folders; safe argument quoting; folder-background paste from file-drop clipboard where supported.
- Installer installs app/shortcuts/Explorer registration; uninstaller removes registrations and app files; upgrade/reinstall leaves no stale verbs.
- Copy integrity: byte equality/large files, directory trees/empty dirs, no-overwrite race, temp cleanup, symlink/reparse rejection, handle-bound path operations, cancellation and injected failures.
- Windows x64 release binary and Setup EXE reproducibility; ZIP listing and SHA-256.

PR #19 was verified before merge at head 591a9d85c3769b0db27f97d6f8facaae752d3cc5: Rust CI run 48712559985 success (Linux 18/18, Windows 17/17); Repository integrity 48712560058 success. It was merged as a752ec7faa7514018a90aa2d0077bd615160c162. Post-merge main CI was queued/in progress when recorded; do not mark it passed until its conclusions are fetched.

Hosted Windows CI proves build/test behavior on that runner only. It does NOT prove Windows 10 22H2 or Windows 11 Explorer context menu, clipboard, installer lifecycle or runtime behavior. Record real OS/build/KB separately when runtime testing is available.



## 2026-12-24 — QA-план горячих клавиш

- Unit: defaults, parse/serialize, modifiers, unsupported keys, duplicate Ctrl/custom assignments.
- Windows integration: RegisterHotKey success; occupied shortcut failure; partial registration rollback; rebind unregisters old ID; toggling off unregisters all; close/restart does not leave registrations; WM_HOTKEY routes to existing copy/paste command path.
- GUI: independent switches, editable shortcuts, visible conflict/error state, persisted settings.
- Regression: Explorer context commands, clipboard file-drop, drag-and-drop and normal Windows shortcuts when both options are off.
- Run fmt, Clippy, all Rust tests, Windows x64 build, installer/Explorer smoke tests and package checks on exact release HEAD.


## Global hotkeys — added tests and required Windows QA

Unit coverage in `src/bin/hotkeys/mod.rs` checks default toggles (Ctrl interception off; custom hotkeys on with Alt+C/Alt+V) and validates custom key input. The Windows CI must additionally compile the Win32 module and run the complete GUI/package workflow. Manual acceptance on Windows 10/11 remains required for: successful registration/unregistration; restart persistence; independent toggles; custom key changes; occupied/reserved combination reporting; Ctrl+C from Explorer selection; Ctrl+V/Alt+V using CF_HDROP and the selected destination; no unintended action when Explorer is not foreground; clean shutdown without stale registrations. A hosted build alone does not certify these interactive behaviors.
