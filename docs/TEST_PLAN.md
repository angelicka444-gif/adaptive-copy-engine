# План тестирования ACE

Текущая проверка: Linux GCC 14.2.0 Release; configure/build passed; CTest 1/1; прямые assertions 15/15. Clang 17 Release и GCC ASan+UBSan указаны в предыдущем отчёте, но в этой сессии не повторялись.

Будущие проверки: scanner (Unicode, длинные пути, overflow, inaccessible entries, symlinks/reparse points, циклы, изменяющееся дерево); copy engine (single/many-small/large/mixed, overwrite/conflict, partial file, disk full, access denied, sharing violation); cancel/resume; SHA-256 integrity; concurrency/deadlock/starvation/handles/memory; физические HDD/SATA SSD/NVMe/USB/network только при доступности; Shell context menu/clipboard/drop Copy-Move/fallback/disable/uninstall/bitness/elevation/Unicode/long paths/undo; Win10 22H2 с ESU status и текущая Win11 GA.

Сравнение с Explorer, FastCopy и Robocopy требует идентичного набора, устройств, файловой системы, состояния кэша и повторов, а также проверки хешей. Физических бенчмарков ещё нет.

### Additional hard-cap regression (2026-12-06)
- Configure minimum per-I/O buffer larger than the maximum total buffer budget.
- Expected: effective total budget must never exceed the configured maximum, including invalid-input fallback.
- Result: PASS; included in 16/16 assertions across GCC Release, Clang Release and GCC ASan+UBSan on Linux.
