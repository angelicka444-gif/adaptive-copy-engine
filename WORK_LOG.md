# Журнал работ

Журнал содержит фактические события по времени. Не удалять неудачные попытки и не переписывать историю так, будто работа шла иначе.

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
