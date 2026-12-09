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
