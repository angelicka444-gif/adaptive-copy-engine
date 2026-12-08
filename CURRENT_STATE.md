# Текущее состояние проекта

**Последняя актуализация:** 2026-12-08  
**Версия продукта:** не установлена; бинарного релиза нет  
**Репозиторий:** https://github.com/angelicka444-gif/adaptive-copy-engine  
**Ветка:** main  
**Статус:** ранний C++17 прототип; добавлен первый однофайловый CopyJob, полный workflow ещё проверяется

## Подтверждённая реализация
- Переносимая библиотека C++17 StrategyPlanner.
- Workload Scanner: рекурсивный/нерекурсивный обход обычных файлов, подсчёт нагрузки, сбор ошибок, защита uint64 от переполнения; после ошибки продвижения итератора обход прекращается с incomplete result.
- Ограничение памяти и глубины очереди согласно конфигурации планировщика.
- Root CMake targets для planner/scanner/copy и соответствующие тестовые executables.
- CopyOneFile: bounded buffer (1–8 MiB), exclusive sibling temporary file, flush/fsync, source size/time recheck, atomic hard-link publication, no-overwrite conflict, cancellation cleanup.

## Проверки и ограничения доказательств
- Planner ранее собирался и тестировался в GCC/Clang/ASan+UBSan конфигурациях.
- Scanner проверялся в standalone harness под GCC/Clang/ASan+UBSan.
- Полная чистая root CMake сборка и оба CTest target подтверждены GitHub Actions на Ubuntu/GCC 15.2.0, Ubuntu/Clang 21.1.8 и Windows/MSVC 19.52.37029.0; каждый job завершился успешно (2/2 CTest).
- Fail-closed обработка iterator increment error проверена POSIX permission-denied regression test; детерминированные entry-status/file-disappearance tests и Windows runtime QA остаются незавершёнными.
- Отдельный workflow Repository integrity проверяет документацию; отдельный C++ workflow собирает root проект и запускает CTest.
- Windows/MSVC, Windows 10/11 и Win32 reparse-point runtime не проверены.

## Не реализовано
Дерево каталогов, CLI/GUI, per-file batch report, подключение StrategyPlanner к операции, hash verification, runtime Windows QA, обнаружение устройств, Explorer integration, installer и физические бенчмарки.

## Изменение рабочего приоритета — 2026-12-08
Предыдущая дорожная карта чрезмерно ставила расширенный scanner QA и подготовительные задачи перед появлением рабочего копировщика. Приоритет изменён на короткий вертикальный путь к end-to-end копированию.

Главная задача теперь — CopyJob с безопасной записью через временный файл, отказом от перезаписи по умолчанию, копированием файлов/деревьев, отменой и проверяемым результатом. Минимальный CLI используется как ранний тестируемый интерфейс. GUI и Explorer integration остаются обязательными для законченного продукта, но выполняются после стабилизации базового движка.

Issue #1 (scanner error/race QA и точный root build) сохраняется как параллельный QA-поток и не должен блокировать независимую реализацию CopyJob. Критические ошибки scanner, затрагивающие используемый путь обхода, всё равно должны быть устранены до его применения.

## Следующие действия
1. [x] Чистая root CMake сборка и CTest на GCC, Clang и MSVC.
2. [x] Первый CopyOneFile API и тесты; GCC/Clang CI завершились успешно, MSVC ещё выполнялся на момент checkpoint.
3. Проверить завершение MSVC CI; исправить выявленные ошибки.
4. Расширить CopyJob на дерево каталогов, per-file outcomes и отмену во время записи.
5. Подключение planner и минимальный CLI.
6. Реальные runtime-проверки на Windows 11 и Windows 10 22H2; CI-сборка MSVC не заменяет эти испытания.
6. GUI, контроль целостности, затем Explorer integration и релизная полировка.

## Неизменные ограничения
- Не заявлять Windows support до реальных Windows build/runtime tests.
- Не заявлять преимущество скорости до воспроизводимых физических benchmarks.
- Лицензия не выбрана; LICENSE не добавлять.
- Не копировать код FastCopy без проверки лицензии и прав.
- Публичный репозиторий не должен содержать секреты и личные данные.
