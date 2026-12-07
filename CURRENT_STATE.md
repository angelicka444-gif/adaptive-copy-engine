# Текущее состояние проекта

**Последняя проверка:** 2026-12-07  
**Версия продукта:** не установлена; бинарного релиза нет  
**Репозиторий:** https://github.com/angelicka444-gif/adaptive-copy-engine  
**Ветка:** main  
**HEAD перед финальным обновлением состояния:** `513c92d35e43b98cca2847f6c7e9e3aec384f17d`  
**Статус:** planner + workload scanner реализованы; полноценный копировщик не реализован

## Подтверждённая реализация
- Переносимая библиотека C++17 StrategyPlanner.
- Детерминированные planner и scanner test executables.
- Scanner API: рекурсивный обход обычных файлов, подсчёт workload, обработка ошибок и защита накопления от uint64 overflow.
- Ограничение памяти и глубины очереди согласно конфигурации планировщика.
- Архитектурные, shell, Windows, licensing и test notes в docs/.

## Проверки
В ходе импорта восстановленный архив был независимо собран в Linux (GCC 14.2.0, CMake Release; CTest 1/1; assertions 16/16). После этого файлы исходника и тестов были вручную перенесены в GitHub через API; точный удалённый snapshot пока не пересобирался локально, поэтому указанная проверка относится к восстановленному архиву, а не является пост-импортной проверкой байт-в-байт удалённой версии.
Clang 17.0.0 и GCC ASan+UBSan успешные результаты описаны как результаты предыдущей сессии и здесь повторно не запускались.

## Не реализовано и не проверено
Реальное копирование файлов, GUI/CLI, отмена/возобновление, per-file manifest/progress scanner, автоматическое определение устройств, Windows discovery, Explorer Shell extension, установщик, хеш-проверка реальных копирований. Нет сборок/испытаний Windows 10/11, физических HDD/SSD/NVMe/USB/сетевых тестов или сравнительных бенчмарков.

## Ограничения и лицензирование
Планировщик принимает описание нагрузки и топологии от вызывающего кода; сам их не обнаруживает. Политика выбора стратегии — гипотеза, не доказанное преимущество скорости. Владелец ещё не выбрал лицензию; LICENSE намеренно не добавлялся. FastCopy source не копировался.

## История и происхождение
Прототип восстановлен из архива AdaptiveCopyEngine-prototype-2026-12-06.zip, доступного в рабочей сессии. Ранее упоминавшиеся локальные Git SHA не были доступны как реальная Git-история восстановленного каталога и не переносятся как подтверждённая история репозитория.

## Следующий этап
1. Ввести injectable filesystem/enumerator seam для детерминированных access-denied и disappearing-entry tests.
2. Добавить scanner cancellation/progress contract и per-file manifest только после оценки RAM/disk overhead.
3. Спроектировать CopyJob state machine, atomic temporary-file commit, overwrite and cancellation semantics.
4. Реализовать и проверить Win32 storage/reparse discovery.
5. Добавить MSVC CI и реальные тесты Windows 11 GA + Windows 10 22H2/ESU.
6. Реализовать Explorer integration через документированные Shell APIs.


## Follow-up verification — 2026-12-06

- Rechecked the current repository snapshot rather than relying on the recovered archive alone.
- Added a regression case for `min_buffer_per_io_bytes > max_buffer_budget_bytes`.
- Fixed `ComputeBufferBudget` and invalid-input fallback so the configured hard maximum wins; a configured minimum can no longer silently raise the maximum.
- Rebuilt the resulting source snapshot with GCC 14.2.0 Release, Clang 17 Release, and GCC Debug ASan+UBSan. Each build passed CTest 1/1 and 16/16 assertions on Linux x86_64.
- This remains planner-only; no Windows or real copy-engine test was performed.


## Scanner increment — 2026-12-07

Branch: main. Код scanner добавлен в include/adaptive_copy/scanner.hpp, src/scanner.cpp, tests/scanner_tests.cpp; root CMakeLists.txt получил ace_scanner и workload_scanner targets. HEAD main перед обновлением состояния: 513c92d35e43b98cca2847f6c7e9e3aec384f17d. Последовательность scanner/source/docs commits опубликована fast-forward; force push не использовался.

Реализовано: regular-file scan, recursive option, inclusive size thresholds, issue collection, checked uint64 accumulation, symlink skip и Win32 FILE_ATTRIBUTE_REPARSE_POINT skip (junction/reparse). Проверены 12 assertions в отдельном scanner CMake harness под GCC 14.2 Release, Clang 17 Release, GCC Debug ASan+UBSan; CTest 1/1 в каждом. Это не root-project clean build и не проверка Windows.

Ограничения: root combined CMake build ещё не выполнен; Windows/MSVC и reparse branch не испытаны; ACL-denied и disappearing-entry cases не имеют deterministic tests; scan не snapshot-consistent, не отменяемый, без progress и per-file manifest. Planner и scanner — пока единственные функциональные модули. Реальное копирование, storage discovery, GUI, Shell extension, installer, integrity verification отсутствуют. Лицензия не выбрана.

Следующая задача: ввести injectable enumeration/filesystem interface для deterministic error/race tests; затем добавить cancellation/progress contract. После этого — CopyJob state machine. Не заявлять Windows support до MSVC/Win10/Win11 QA.


Build report for this increment: docs/BUILD_REPORT_2026-12-07.md. It records exact standalone harness commands, 3 successful compiler/sanitizer configurations, 12 assertions, and the explicit non-tested areas. The report file was added in commit 4d37a2dd1ed6bed3d790f5b5500ada992eea91e2.


## Independent QA audit — 2026-12-07
Remote source review and Git history verification were performed at HEAD b2e5c5f85703c0cd9903f19c3d62ef1faaf7ada8. Scanner implementation is present; earlier status text that called scanner unimplemented was stale. Previous 12-assertion scanner runs used a standalone harness, not a clean build of the exact root project. This audit could not clone because github.com DNS resolution failed, so it ran no local build. Repository integrity workflow 47749369408 passed but is not a build/test result. Issue #1 tracks deterministic iterator/access/race tests and exact-root GCC/Clang validation. Full audit and next-session acceptance criteria: docs/QA_HANDOFF_2026-12-07.md.
