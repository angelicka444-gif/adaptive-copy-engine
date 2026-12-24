# Журнал работ

Журнал содержит фактические события по времени. Не удалять неудачные попытки и не переписывать историю так, будто работа шла иначе.

## 2026-12-22 — StrategyPlanner подключён к реальному batch execution (PR #22)

- Исправлена исходная проблема: GUI больше не проходит выбранные файлы и папки последовательно. Он передаёт batch в `parallel_copy`, где собирается workload, строится `CopyPlan`, создаётся bounded sync queue и запускаются worker threads.
- Для каждого worker ограничивается буфер согласно `buffer_bytes_per_io_slot`; суммарная параллельность ограничена `io_queue_depth`, а для `ManySmallFiles` дополнительно учитывается `metadata_workers`.
- File data продолжает копироваться через capability-based CopyJob; временные файлы публикуются атомарно без перезаписи. Создание каталогов выполняется через capability helper, запрет symlink/reparse сохраняется.
- GUI отображает выбранную стратегию, параметры очереди, запущенное число worker threads и per-file результат.
- Добавлены тесты параллельного дерева, пустых каталогов, конфликтов, symlink rejection и pre-cancel.
- Физические типы/идентификаторы устройств пока неизвестны; этот PR не утверждает, что распознаёт HDD/SATA/NVMe/сетевую топологию, и не обещает прирост скорости.
- Кодовые изменения на момент записи: `3738acf`, `7e174a3`, `5d88afb`, `bc4efe2`, `bdbadc2`, `4dc722e`. PR #22 не слит.
- GitHub Actions для итогового HEAD ещё должны быть проверены; build/test PASS не заявляется до фактического завершения jobs.

## 2026-12-06 — Инициализация публичного репозитория

- Владелец создал публичный репозиторий `angelicka444-gif/adaptive-copy-engine`.
- Проверено через GitHub API: репозиторий существует, visibility = public, default branch = main, до инициализации размер = 0.
- Создан первый коммит с `README.md`: `be7c97020e227bb27164e631a445c948fbf22f9f`.
- Подготовлена начальная структура переносимой документации проекта.
- В доступной библиотеке и подключённых репозиториях на момент настройки не найдены материалы, которые можно достоверно идентифицировать как исходники ACE. Найденные рядом C++-исходники относятся к отдельному проекту PW Tool и не должны ошибочно импортироваться в ACE.
- Статус реализации оставлен неизвестным; не сделано предположений о языке, архитектуре или алгоритме.

## 2026-12-06 — Зафиксировано правило критической эскалации

- Владелец распорядился не беспокоить его по ACE, кроме супер-критических вопросов.
- Правило внесено в инструкции проекта и действующих автоматизаций: обычные решения принимать автономно; некритические блокировки изолировать и обходить; рутинные статусы и уточнения не отправлять.

## 2026-12-06 — Импорт восстановленного прототипа

- В репозиторий импортирован C++17/CMake StrategyPlanner с первичными тестами и документацией.
- Зафиксированы результаты GCC/Clang/sanitizer для доступного snapshot; не заявлялась Windows-проверка.

## 2026-12-07 — Workload Scanner и независимый QA

- Добавлены scanner API, реализация, тесты и CMake target.
- Проверены отдельные scanner harness конфигурации GCC 14.2 Release, Clang 17 Release и GCC Debug ASan+UBSan.
- Полная чистая сборка точного root проекта осталась неподтверждённой.
- Независимый QA выявил необходимость deterministic iterator/access/race tests; создан issue #1: https://github.com/angelicka444-gif/adaptive-copy-engine/issues/1.
- QA handoff: `docs/QA_HANDOFF_2026-12-07.md`.

## 2026-12-08 — Ускорение дорожной карты

- Пересмотрен порядок разработки: расширенный scanner QA больше не является длительным предварительным этапом для независимой реализации копировщика.
- Главный приоритет перемещён на первый end-to-end CopyJob: однофайловое копирование, безопасная запись через временный файл, отказ от перезаписи по умолчанию, копирование деревьев, отмена, отчёт по каждому файлу и минимальный CLI.
- Обновлены `ROADMAP.md` и `CURRENT_STATE.md`.
- Создан главный продуктовый issue #2: https://github.com/angelicka444-gif/adaptive-copy-engine/issues/2.
- Issue #1 сохранён как отдельный QA-поток; он не блокирует независимую разработку, кроме случаев, когда доказанный дефект напрямую затрагивает используемый код.
- Это изменение плана, а не заявление о том, что CopyJob уже реализован. Реальное копирование по-прежнему отсутствует на момент записи.


## 2026-12-08 — Cross-platform CI и исправление compile-блокеров

- Добавлен и слит workflow `.github/workflows/cpp-ci.yml` с матрицей Ubuntu/GCC, Ubuntu/Clang и Windows/MSVC.
- Первый запуск полного root build выявил:
  - GCC/Clang: несовпадающие типы в `std::min(cap, sixteenth)`, вызванные делением `uint64_t` на литерал `16ULL` на LP64.
  - MSVC: имя `small` в scanner совпало с макросом Windows SDK.
- Исправлено без изменения алгоритма выбора стратегии: использованы явно типизированные делители `std::uint64_t{16}` / `std::uint64_t{8}`, переменная переименована в `is_small`, Win32-only неиспользуемый параметр явно помечен.
- Устранена хрупкость документационного валидатора: вместо требования даты `2026-12-06` проверяется валидная ISO-дата в поле `Последняя актуализация`.
- PR #6: https://github.com/angelicka444-gif/adaptive-copy-engine/pull/6 — merged.
- Проверка PR: run #5 PASS на GCC 15.2.0, Clang 21.1.8 и MSVC 19.52.37029.0; 2/2 CTest на каждой платформе.
- Проверка main: run #7 PASS на том же matrix; main HEAD `05dacd65ab76ae4ada238bb54e27efabb33241db`.
- Продуктовый статус не меняется: реальное копирование и CopyJob ещё не реализованы. Issue #1 остаётся открытой из-за scanner error-path QA.


## 2026-12-08 — Verify C++ CI path filtering

- Added path filters so the GCC/Clang/MSVC matrix runs only when CMake files, C++ headers/sources/tests, presets or the C++ workflow change.
- Verified docs-only PR #10: Repository integrity run #84 passed; no C++ matrix run was created.
- Verified docs-only merge push: Repository integrity run #85 passed; no C++ matrix run was created.
- Before filtering, two documentation-only C++ matrix runs took 39 and 42 seconds wall-clock (runs #10 and #9). The filter prevents this unnecessary three-runner matrix for text-only updates.
- The C++ matrix itself remains active for code/build changes and when the workflow file changes; PR #9 run #12 and main push run #13 passed all three toolchains.


## 2026-12-08 — Scanner iterator failure now stops safely

- Updated scanner to stop immediately after `recursive_directory_iterator::increment(ec)` reports an error. The issue path, operation and error are preserved; partial workload remains available but `complete=false`.
- Added a POSIX permission-denied subtree regression test for the iterator advancement error path; the test checks incomplete status and retained directory context, then restores permissions.
- PR #12 merged: https://github.com/angelicka444-gif/adaptive-copy-engine/pull/12.
- PR CI run #14 and main push run #15 passed GCC 15.2.0, Clang 21.1.8 and MSVC 19.52.37029.0; both CTest targets passed on each.
- Remaining scanner QA: injected entry-status failure and file-disappearance tests, Windows ACL/reparse-point runtime coverage, and concurrent tree mutation.


## 2026-12-08 — Первый CopyJob vertical slice

- Проверены актуальные main HEAD, корневое дерево, AGENTS.md, CURRENT_STATE.md, открытые issues #1/#2 и профильные API/тесты.
- Добавлены `include/adaptive_copy/copy_job.hpp`, `src/copy_job.cpp`, `tests/copy_job_tests.cpp`; root CMake регистрирует библиотеку `ace_copy` и CTest `copy_job`.
- Реализован CopyOneFile: регулярный нессылочный источник, ограниченный буфер до 8 MiB, эксклюзивное создание временного файла в каталоге назначения, запись и flush/fsync, проверка размера/mtime источника, публикация через атомарный hard link без замены существующего target, отмена с удалением только активного temp.
- Добавлены тесты копирования 3 MiB+17 байт с проверкой байтов, no-overwrite conflict, предварительной отмены и некорректного размера буфера.
- Commit: `477e37e462f0d4cb1cbd66a8c91d5749bec7cec2`.
- CI exact commit: GCC PASS и Clang PASS (root configure/build/CTest); MSVC build был ещё in_progress на момент записи. Repository integrity PASS.
- Ограничения: hard-link publication может быть недоступна на отдельных файловых системах/политиках; в таком случае операция завершается ошибкой и не использует небезопасный rename fallback. Это пока однофайловый primitive, не дерево/CLI; метаданные не сохраняются; Windows runtime на пользовательских ОС не подтверждён.


## 2026-12-08 — Minimal CLI and final cross-toolchain verification

- Added `src/cli.cpp`: `ace_cli copy <source-file> <destination-file>`; Windows entry point uses `wmain`/wide paths. Exit codes: 0 copied, 1 failure, 2 destination conflict, 3 cancelled, 64 usage.
- CLI asks StrategyPlanner for a conservative plan with unknown endpoint identity and uses its bounded buffer selection; no storage topology/performance benefit is claimed.
- Added CMake integration smoke test: copies a file whose paths contain spaces, compares bytes with `cmake -E compare_files`, then verifies the second attempt returns conflict.
- Added a regression assertion that cancellation removes the active `.ace-tmp-` file. Moved bounded-buffer allocation before temp-file creation and return a failure on `bad_alloc`, preventing a temp-file/descriptor leak if allocation fails.
- Final code commit: `52b571a236e0bbaeaf98d8d18ca6c12ab861642a`.
- CI run #? (run ID `47986769257`): GCC, Clang and MSVC all completed successfully; root configure/build and CTest passed on all three. Repository integrity passed for this exact commit.
- The previous commit `0b3e386dd68f982a7002d8be80df0fe5bcc938a9` also passed GCC/Clang CTest; its MSVC job was cancelled by the subsequent commit after its Build and CTest steps had already succeeded.
- Local checkout/build was not possible because this container could not resolve github.com; all claimed build/test evidence is from GitHub Actions.
- Remaining limitations: only single-file copy is implemented; no tree batch/report, mid-stream cancellation stress, deterministic disk-full/read/write injection, metadata preservation, source-handle race-proofing, hashes, Windows 10/11 runtime validation, or Explorer integration. Hard-link publication deliberately fails closed on filesystems without hard-link support.


## 2026-12-08 — Directory CopyJob and CLI integration

- Added CopyDirectoryTree to src/copy_job.cpp: recursive traversal, creation of destination directories (including empty ones), merge into an existing destination root, no-overwrite file publication, maximum depth, cancellation, per-file callback outcomes and streamed directory issues.
- The traversal rejects a destination nested under the source, rejects linked/reparse source and destination roots, skips symlinks/reparse entries, and stops on iterator advancement errors. A completed file remains published and is reported if a later file is cancelled.
- Expanded ace_cli copy <source-file-or-directory> <destination> to handle both source types. It runs the scanner as advisory input for StrategyPlanner, clamps the chosen per-slot buffer to 64 KiB–8 MiB, prints per-file outcomes and a summary, and returns conflict/failure/cancel exit codes.
- Added CTest coverage for nested/empty directories, exact bytes, no-overwrite conflict, nested-destination rejection, depth cap, cancellation after a completed file and symlink handling.
- First tree commit f77b5342165be0f370e16dbcc199c6daf7347031 had a Windows CI failure: the symlink test expected an issue, while the implementation correctly classified a file symlink as a skipped per-file outcome.
- Follow-up 6c921c03e89d66f5c407b505deba6155e7469891 corrected Windows reparse detection and the expected outcome. CI run 47991760669 passed GCC, Clang and MSVC; all 4 CTest targets passed on each. Repository integrity run 47991760612 passed.
- This change extends tests for directory symlink, linked source root and linked destination root. The new tests are pending CI at the time of this log entry.
- Remaining risks: source size/mtime recheck is not a snapshot; Windows runtime tests on actual Windows 11/10 22H2, long paths, ACL/share violations, disk-full and concurrent mutation are still absent. Hard-link publication remains fail-closed where unsupported.


## 2026-12-08 — Correct test-fixture placement after CI caught regression

- The symlink regression-test extension in commit adf53fe85de28f5c43dcef192b1b0f3aaa316311 failed to compile: its fixture references preceded declarations; GCC also warned about accidentally multi-character newline literals.
- The failed run is recorded explicitly: GitHub Actions run 48000999734. The production implementation was not implicated by this build failure.
- Moved the added tests after source/destination fixture creation and corrected newline literals. A fresh matrix run is required before marking these cases verified.


## 2026-12-08 — Bound Workload Scanner diagnostic memory

- Added ScanOptions::maximum_retained_issues with a default cap of 1024 and ScanResult::dropped_issue_count. Errors always set complete=false; excess diagnostic records are counted instead of accumulated.
- The CLI's advisory scan sets the retained issue limit to zero because it needs only the workload summary and completeness flag. This bounds diagnostic RAM during pre-scan of trees with many access/errors.
- Added a regression test for zero-retention behavior.
- CI verification is pending at this log entry; do not treat the scanner memory cap as verified until the matrix finishes.


## 2026-12-08 — Bounded scanner diagnostics verified

- Commit 9606fecc829c44f9855799880cd30e8822767d69: Workload Scanner retains at most 1024 diagnostics by default, reports excess count separately, and always marks a scan incomplete on errors. CLI sets retained diagnostic limit to zero for advisory pre-scan.
- Added a test proving zero-retention mode preserves incomplete status and increments dropped_issue_count.
- GitHub Actions run 48001889217 passed root configure/build and all 4 CTest targets on Ubuntu/GCC, Ubuntu/Clang and Windows/MSVC. Repository integrity run 48001889244 passed.


## 2026-12-08 — Reject symlink/reparse points in path ancestors

- Added a shared path-component preflight that inspects every existing component with symlink_status and, on Windows, FILE_ATTRIBUTE_REPARSE_POINT.
- CopyOneFile validates the complete source path and destination parent before opening/creating files.
- CopyDirectoryTree validates source path components and destination parent before canonicalization or destination creation.
- Added regression tests for source ancestor links and destination parent links, covering both file and tree copy and asserting no alias-based output.
- This narrows the symlink-following surface but is not a race-free guarantee against concurrent component replacement; handle-based open/reparse validation remains future hardening.
- CI is pending; no build/test result is claimed yet.


## 2026-12-08 — Expand CopyOneFile failure-path tests

- Added regression coverage for missing source, missing destination parent, directory passed as a file source, and source/destination identity.
- Assertions verify no output or destination parent is created on failures and same-path conflict preserves source bytes.
- CI pending.


## 2026-12-08 — CopyOneFile failure-path tests verified

- Commit dc3dc8b34ad8127ccf5f89cac493f5110c699da3 adds tests for missing source, missing destination parent, directory passed as a file source, and source/destination identity.
- Tests verify no output or destination parent is created on failures and same-path conflict preserves source bytes.
- GitHub Actions run 48002606642 passed root configure/build and all 4 CTest targets on Ubuntu/GCC, Ubuntu/Clang and Windows/MSVC.
- Repository integrity run 48002606671 passed.


## 2026-12-08 — Directory merge and empty-tree regression coverage

- Added assertions that tree merge preserves files which exist only in the destination.
- Added an empty-source-tree test that expects a completed operation and an empty destination directory.
- CI pending.


## 2026-12-08 — Directory merge and empty-tree tests verified

- Commit 7c28aaa9712762727c366adfdd3bed9eb36efcdb adds regression coverage proving destination-only files survive a tree merge and an empty source directory produces an empty destination directory.
- GitHub Actions run 48002864290 passed root configure/build and all 4 CTest targets on Ubuntu/GCC, Ubuntu/Clang and Windows/MSVC.
- Repository integrity run 48002864390 passed.


## 2026-12-09 — Проверка актуального HEAD и checkpoint

- Проверен `main`: `69ab72df75c95e75177aa4a2c91fbcba25e752a0`, parent `7c28aaa9712762727c366adfdd3bed9eb36efcdb`; HEAD commit message: `docs: record directory merge regression results`.
- Повторно проверены открытые issues #1 и #2. Issue #2 остаётся главным продуктовыми треком; issue #1 — независимый scanner QA.
- Для HEAD `69ab72d` найден Repository integrity push run `48003075070` со статусом success. C++ matrix run для этого SHA в push runs не найден. Не приписываю текущему HEAD результаты matrix от иных SHA.
- Попытка получить локальный checkout (`git clone --depth 1 ...`) остановилась до checkout: `Could not resolve host: github.com`. Root build и CTest на точном HEAD в этой среде не выполнялись.
- Повторный review `src/copy_job.cpp`: остаётся pathname-based TOCTOU между проверкой reparse-компонентов и открытием source/temp/publish path; сравнение размера и mtime не гарантирует неизменность содержимого. Код в этой сессии не менялся, поскольку невозможно проверить корректность платформенного исправления сборкой/тестами.
- Следующий checkpoint: handle-bound source open + безопасное создание/publish для Windows/POSIX, fault-injection seam, cancellation-during-write, затем GCC/Clang/MSVC root matrix.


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


## 2026-12-11 — Why Rust appeared as 0% and foundation merged to main
- Verified root cause: Rust implementation existed remotely in branch `rust/strategy-planner-foundation` and Draft PR #19 (27 commits), but main still contained only legacy C++ product tree plus CI filter commit. Thus default-branch language display showed 0% Rust and main page appeared stale. Rust commits were uploaded, but not merged.
- Verified PR #19 head `591a9d85c3769b0db27f97d6f8facaae752d3cc5`; Rust CI run `48712559985` passed (Linux 18/18, Windows 17/17); Repository integrity `48712560058` passed.
- Updated PR description with exact evidence and scanner gaps, marked ready, merged. Merge commit: `a752ec7faa7514018a90aa2d0077bd615160c162`. Verified main contains Cargo.toml, src/lib.rs, src/strategy.rs and src/scanner.rs.
- Post-merge Rust CI run `48848070442` queued; Repository integrity `48848070357` in progress at last check. Do not claim these runs passed until fetched.
- Owner reset scope: Windows x64 desktop v1.0.0 with GUI, Explorer integration and installer by 2026-12-31; CLI-only is not acceptable.
- Added mandatory rule: each productive iteration must upload a GitHub commit, verify remote SHA, update PR, and merge green completed vertical slices promptly. Git Data API is fallback where shell git/DNS is unavailable.


## 2026-12-24 — пять обязательных исправлений Windows GUI и Explorer

Владелец добавил требования: иконка у EXE в Проводнике, GUI без консольного окна, объяснение выбранного алгоритма, отображение фактической многопоточности, управление Explorer integration из настроек GUI.

### Документация до реализации
- Добавлен `OWNER_ACCEPTANCE_2026-12-24.md` с критериями приёмки по каждому пункту: commit `a5231397937f219b5072677098521a18f595792b`.
- Требования REQ-017…REQ-021 добавлены в `REQUIREMENTS.md`: commit `2d083d755417f257c42e848f6dd14859a73a82f1`.
- Ссылка добавлена в README: commit `f96dee7c9a50af8cd298675fd0ebb582f49ce8cf`.

### Изменения кода
- REQ-017: `790a346e72496dcf83b6fd4934778e0e796d51a7` добавил build-resource wiring и workflow шаг проверки; `538b813027a61fd6c40db33f0956aae95f314b1c` заменил ICO на корректный 48×48 ресурс и добавил иконку Setup/Uninstaller в NSIS.
- REQ-018: `e04fad7820afea363231c31581c3c49ebf3e5396` задаёт Windows GUI subsystem только для `ace-gui`, не меняя subsystem CLI `ace`.
- REQ-019/REQ-020: `6686901027155359c76f6c449027a52c0f5717bc` добавляет observer API к parallel copy. CopyPlan передаётся до начала копирования; live counters обновляются при постановке/взятии задач и старте/окончании worker. UI показывает алгоритм, причины выбора, входные данные, активные и ожидающие потоки, queue capacity и buffer per worker.
- Дополнительное исправление захвата атомарных счётчиков scoped worker-потоками: `4aa071737fe01cf7f0f9a1915492dd78fa89b188`.
- REQ-021: `fa341688c5a59f1078b0b2a65a17b18e91e0e025` добавляет в GUI управление per-user Explorer verbs и в NSIS маркер владельца ACE. Команды реестра запускаются с CREATE_NO_WINDOW.

### Статус публикации
- Все перечисленные коммиты находятся в ветке `work/v1.0-copy-core`.
- Новая сборка/тесты/runtime-проверки не выполнялись по распоряжению владельца «без проверок».
- Бинарники из прежней публикации не обновлялись: они не содержат новые изменения. Не считать старый EXE/ZIP релизом этих исправлений.
- PR #22 не слит; default branch `main` не содержит перечисленные изменения.
- Итоговый статус пяти требований: код внесён, проверка и свежая бинарная публикация отсутствуют.

- Дополнительный P5 fix `2fa56b9f53f3ee4474be99327dfc41d45b6b407b`: повторная установка интеграции допускает повторное использование неактивных пустых shell-ключей, оставленных после удаления; существующие активные чужие обработчики по-прежнему не перезаписываются.


### 2026-12-24 — Packaging без quality gates

- По прямому указанию владельца упаковочный workflow переведён в режим compile/package-only: `3c391a27e6b5d7b66b951cfc6bc1e687c150b9e6`.
- Удалены fmt, Clippy, unit tests, PE icon resource check, GUI screenshot stage, installer/Explorer smoke checks.
- Оставлены Windows x64 release build, NSIS Setup, portable ZIP, SHA-256 и commit assets в `temporary-release-files`.
- Последний push workflow должен собрать актуальный branch snapshot автоматически. Я не запускал и не ожидаю проверки результатов; пока нет подтверждения завершения job и появления новых бинарников, ссылки на старые пакеты не являются релизом этих исправлений.
- Это временная публикация файлов в ветке, не GitHub Release/tag.


## 2026-12-24 — Full QA recovery and SemVer correction

- The first full QA attempt on the five GUI/Explorer patches failed before compilation at `cargo fmt --all -- --check`. The diff was fetched from GitHub Actions logs; formatting fixes were applied in code commits `4cf47d17a0ede7cbd89a4f4f1b66f18c486826a2` and subsequent updates.
- During review of `parallel_copy`, live queue telemetry was made race-safe with a small state mutex around successful producer enqueue and worker dequeue/counter transitions. A regression test now observes plan snapshots, active workers, bounded queue counts and final zero-active state.
- Explorer registration ownership is tightened: existing foreign command handlers are refused; ACE keeps an ownership marker for inactive keys so the integration can be reinstalled; foreign command values are not removed.
- Added GUI-subsystem-safe file-backed CF_HDROP/paste probes and an Explorer integration install/remove/reinstall self-test.
- Canonical product version corrected from Cargo `0.1.0` plus hard-coded NSIS/ZIP `1.0.0` to Cargo `1.0.1`; workflow derives installer, portable filename, PE version fields, CLI/GUI version display, checksum and v1.0.1 tag/release from that source.
- Old 1.0.0 temporary artifacts are classified as stale; they are not an official release and do not contain the five fixes.
- Current full QA workflow is restored; outcome is pending Actions. No PASS is claimed until exact-head jobs complete.



## 2026-12-24 — Требования горячих клавиш ACE

- По запросу владельца в реестр требований добавлены REQ-022…025: отдельное включение Ctrl+C/Ctrl+V; пользовательские переназначаемые сочетания, defaults Alt+C/Alt+V; сохранение; диагностика конфликтов; lifecycle штатного RegisterHotKey без hooks/injection.
- Ctrl interception default OFF; custom shortcuts default ON. Эти переключатели независимы.
- Команды должны вызывать существующий поток ACE copy/paste, а не реализовывать отдельный механизм копирования.
- Документация обновлена до начала реализации; QA и релиз ещё не выполнены.


## 2026-12-24 — REQ-022…025: глобальные горячие клавиши ACE

- Добавлен `src/bin/hotkeys/mod.rs`: отдельный поток регистрации системных сочетаний, RegisterHotKey/UnregisterHotKey, обработка WM_HOTKEY, безопасная остановка потока и явный статус ошибок регистрации.
- Добавлены независимые настройки перехвата Ctrl+C/Ctrl+V (default OFF) и пользовательских сочетаний (default ON, Alt+C/Alt+V). Пользовательские клавиши выбираются из латинских букв и цифр; одинаковая клавиша для copy/paste отклоняется.
- Настройки сохраняются в `%APPDATA%\\ACE\\settings.ini`; интерфейс позволяет включать функции и переназначать клавиши.
- Copy получает выделение только из активного Проводника, используя стандартное Ctrl+C и CF_HDROP; Paste читает CF_HDROP и передаёт пути существующей очереди ACE, после чего запускается существующий batch executor.
- Добавлены unit tests для значений по умолчанию и валидации клавиш.
- Кодовый commit: `6084264a79ef23c018c04ed4405c448246f8d28e` (ветка PR #22). Репозиторий сохранён на основе полного дерева предыдущего commit.
- Важно: на момент записи exact-head CI ещё не подтверждён. Не заявлять fmt/Clippy/tests/build/package PASS до фактического результата. Нужна проверка на Windows 10/11, включая конфликты сочетаний и поведение в сторонних приложениях.

## 2026-12-24 — Scanner fail-closed traversal bound

- Added a hard maximum recursion depth of 256 to workload scanning; deeper paths produce a bounded diagnostic and make the scan incomplete rather than continuing recursion.
- Scanner now rejects all Windows filesystem reparse points by `FILE_ATTRIBUTE_REPARSE_POINT`, not only entries reported as symbolic links. Unix symbolic links are treated the same way.
- Excluded links/reparse points are now visible as incomplete scan diagnostics instead of being silently omitted from the planner's workload estimate.
- Added regression coverage for the depth guard and fail-closed symbolic-link handling. Copy execution remains separately capability-based; the scanner is advisory and does not authorize file opens.


## 2026-12-24 — Fix NSIS registry path normalization

- Exact-head Windows CI passed formatting, Clippy, Rust tests, x64 build, PE resource/subsystem/version audit, GUI screenshot and NSIS build.
- Installer/Explorer smoke reached the GUI integration lifecycle test and reported that the freshly installed wildcard shell key existed but its ACE ownership marker was not visible to the GUI registry reader. The NSIS script encoded registry separators as doubled backslashes while the Rust implementation queries canonical single-separator paths.
- Normalized NSIS registry paths and command subkeys to single backslashes, including uninstall paths. This preserves the HKCU-only scope and does not broaden ownership or deletion behavior.
- This is a targeted root-cause correction; it is not marked fixed until the new exact-main Windows smoke and release packaging complete.


## 2026-12-24 — Fix Windows installer smoke wait semantics

- Root cause of the long-running installer smoke step: PowerShell `Start-Process -Wait` waits for the process tree, and the NSIS finish-page run option can launch the long-lived ACE GUI as an installer child. The smoke test then waited for the GUI to close instead of waiting only for Setup/Uninstall to exit.
- Replaced process-tree waits with bounded waits on the installer/uninstaller process handles (60 seconds), with explicit termination and diagnostics on timeout. The smoke test closes the GUI child after confirming installation, then continues with registry, clipboard and CLI probes.
- This fixes the CI harness deadlock; full Explorer lifecycle and packaging still require a successful rerun.


## 2026-12-24 — Bound Explorer COM smoke invocation

- The installer process wait was corrected to wait only for Setup/Uninstall, not the process tree.
- The Explorer smoke test also invoked Shell COM verbs synchronously. Because a verb launches a persistent GUI process, COM invocation could block before the test reached its process poll. The test now invokes COM in a disposable background PowerShell job, observes the launched ACE process independently, and terminates the job/GUI after confirmation.
- Added a 10-minute hard timeout to this smoke step. The workflow must complete the remaining CF_HDROP, CLI cancellation, uninstall and packaging checks before release publication.


## 2026-12-24 — Bound GUI CF_HDROP smoke probes

- The next smoke run progressed through installation and Explorer Shell COM invocation but did not complete the file-backed CF_HDROP/CLI cancellation stage before the step timeout.
- Replaced direct GUI-subsystem executable invocations in PowerShell with explicit ProcessStartInfo launches and 15-second process-handle timeouts. Added stage markers around CF_HDROP and CLI cancellation probes so the next run identifies the exact blocking operation.
- No runtime QA result is inferred from a timed-out step; packaging remains gated on a complete smoke pass.


## 2026-12-24 — Read Explorer registry values through Win32 API

- Exact Windows smoke showed the GUI could not see the ACE ownership marker on the wildcard class key even though PowerShell confirmed the installer wrote it. The failure occurred in the GUI registry lifecycle test and prevented the real Shell COM verb from launching.
- Replaced `reg.exe query` for registry reads with direct `RegOpenKeyExW` / `RegQueryValueExW` / `RegCloseKey` calls. This treats the literal `*` class key as a normal registry path and avoids command-line query parsing ambiguity. Write/delete operations remain scoped to the existing ACE HKCU keys.
- Windows x64 compile, Clippy, tests and the full Explorer smoke must pass before release publication.


## 2026-12-24 — Format Win32 registry query implementation

- Applied the exact rustfmt layout requested by the first Windows CI run after introducing direct Win32 registry reads. No behavior changes in this formatting-only correction.


## 2026-12-24 — Windows Clippy fix and early EXE delivery

- Fixed Clippy's `chunks_exact_to_as_chunks` error in the UTF-16 registry value decoder by using slice `as_chunks::<2>()`; behavior is unchanged.
- Added an emergency Windows binary bundle step after NSIS Setup generation and before Explorer smoke. When GUI, CLI and Setup exist, CI packages all three executables plus version/build commit metadata and SHA-256 checksums, then uploads the bundle as a workflow artifact before running long integration probes.
- This artifact is a direct delivery path for the Windows binaries; it is not an official GitHub Release and does not override QA status.


## 2026-12-24 — Fix final Registry-provider QA command

- Exact-head CI passed formatting, Clippy, Rust tests, x64 build, PE icon/subsystem/version audit, GUI launch/screenshot, NSIS installation, Explorer registration lifecycle, shell verb probes, file-backed CF_HDROP probes and CLI CTRL+BREAK cancellation (exit 130, without publishing a partial destination).
- The remaining failure was in the PowerShell test harness: the Registry provider's `New-Item` cmdlet does not expose `-LiteralPath`. The test now uses its supported `-Path` parameter to add a third-party sentinel child under the ACE-owned shell key before testing uninstaller preservation.
- Fresh emergency bundle was uploaded before this smoke step: artifact `17789963074`, built from commit `50b99d1e412960a335017a09168ee01a88697c9d`. Installer, GUI and CLI SHA-256 values were checked locally against the bundled manifest. This is not yet a GitHub Release.


## 2026-12-24 — Explicit uninstall ownership-marker cleanup

- After fixing the Registry provider's unsupported `New-Item -LiteralPath` call, the full Windows smoke progressed through CLI cancellation and third-party data preservation setup, then found the `ACE.Owner` marker still present on the wildcard class shell key after uninstall.
- Added a final, explicit cleanup pass in the NSIS uninstall section for the three exact ACE-reserved HKCU shell paths. It deletes `ACE.Owner` only when its value equals `Adaptive Copy Engine`; it does not delete third-party values or child keys.
- Full exact-main Windows smoke must rerun before official Release publication.
