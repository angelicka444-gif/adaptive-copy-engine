# Текущее состояние проекта

**Последняя проверка:** 2026-12-06  
**Версия продукта:** не установлена; бинарного релиза нет  
**Репозиторий:** https://github.com/angelicka444-gif/adaptive-copy-engine  
**Ветка:** main  
**Проверенный HEAD после импорта:** `f38b89d38f6ae535292277b3cf0b43027385ceb5`  
**Коммит исходника:** `9d9ba5e068608952e5153d223dfa4a94df64dbb1`  
**Коммит тестов:** `403c6815d36f7ae53383e37d9104c5b8e984ecbc`  
**Статус:** исходный прототип стратегии импортирован; полноценный копировщик не реализован

## Подтверждённая реализация
- Переносимая библиотека C++17 StrategyPlanner.
- Детерминированный тестовый исполняемый файл.
- Ограничение памяти и глубины очереди согласно конфигурации планировщика.
- Архитектурные, shell, Windows, licensing и test notes в docs/.

## Проверки
В ходе импорта восстановленный архив был независимо собран в Linux (GCC 14.2.0, CMake Release; CTest 1/1; assertions 16/16). После этого файлы исходника и тестов были вручную перенесены в GitHub через API; точный удалённый snapshot пока не пересобирался локально, поэтому указанная проверка относится к восстановленному архиву, а не является пост-импортной проверкой байт-в-байт удалённой версии.
Clang 17.0.0 и GCC ASan+UBSan успешные результаты описаны как результаты предыдущей сессии и здесь повторно не запускались.

## Не реализовано и не проверено
Реальное копирование файлов, GUI/CLI, отмена/возобновление, scanner, автоматическое определение устройств, Windows discovery, Explorer Shell extension, установщик, хеш-проверка реальных копирований. Нет сборок/испытаний Windows 10/11, физических HDD/SSD/NVMe/USB/сетевых тестов или сравнительных бенчмарков.

## Ограничения и лицензирование
Планировщик принимает описание нагрузки и топологии от вызывающего кода; сам их не обнаруживает. Политика выбора стратегии — гипотеза, не доказанное преимущество скорости. Владелец ещё не выбрал лицензию; LICENSE намеренно не добавлялся. FastCopy source не копировался.

## История и происхождение
Прототип восстановлен из архива AdaptiveCopyEngine-prototype-2026-12-06.zip, доступного в рабочей сессии. Ранее упоминавшиеся локальные Git SHA не были доступны как реальная Git-история восстановленного каталога и не переносятся как подтверждённая история репозитория.

## Следующий этап
1. Реализовать scanner API с обработкой overflow, inaccessible entries, reparse points и cycles.
2. Добавить тесты сканирования на временных деревьях.
3. Спроектировать CopyJob state machine и semantics временных файлов, замены и отмены.
4. Реализовать Win32 storage discovery после выделения абстракции.
5. Спроектировать отдельный out-of-process worker и минимальную COM shell extension.
6. Добавить MSVC CI и реальные тесты Win10/Win11.


## Follow-up verification — 2026-12-06

- Rechecked the current repository snapshot rather than relying on the recovered archive alone.
- Added a regression case for `min_buffer_per_io_bytes > max_buffer_budget_bytes`.
- Fixed `ComputeBufferBudget` and invalid-input fallback so the configured hard maximum wins; a configured minimum can no longer silently raise the maximum.
- Rebuilt the resulting source snapshot with GCC 14.2.0 Release, Clang 17 Release, and GCC Debug ASan+UBSan. Each build passed CTest 1/1 and 16/16 assertions on Linux x86_64.
- This remains planner-only; no Windows or real copy-engine test was performed.


## Scanner increment — 2026-12-07

Branch: main. Код scanner добавлен в include/adaptive_copy/scanner.hpp, src/scanner.cpp, tests/scanner_tests.cpp; root CMakeLists.txt получил ace_scanner и workload_scanner targets. HEAD main перед этим обновлением состояния: 76af5938a9de6e1498f45b42cf2bc70c1d224ebe. Последовательность scanner/source/docs commits опубликована fast-forward; force push не использовался.

Реализовано: regular-file scan, recursive option, inclusive size thresholds, issue collection, checked uint64 accumulation, symlink skip и Win32 FILE_ATTRIBUTE_REPARSE_POINT skip (junction/reparse). Проверены 12 assertions в отдельном scanner CMake harness под GCC 14.2 Release, Clang 17 Release, GCC Debug ASan+UBSan; CTest 1/1 в каждом. Это не root-project clean build и не проверка Windows.

Ограничения: root combined CMake build ещё не выполнен; Windows/MSVC и reparse branch не испытаны; ACL-denied и disappearing-entry cases не имеют deterministic tests; scan не snapshot-consistent, не отменяемый, без progress и per-file manifest. Planner и scanner — пока единственные функциональные модули. Реальное копирование, storage discovery, GUI, Shell extension, installer, integrity verification отсутствуют. Лицензия не выбрана.

Следующая задача: ввести injectable enumeration/filesystem interface для deterministic error/race tests; затем добавить cancellation/progress contract. После этого — CopyJob state machine. Не заявлять Windows support до MSVC/Win10/Win11 QA.
