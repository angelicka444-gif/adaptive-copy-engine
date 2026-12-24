# План тестирования ACE

Текущая проверка: Linux GCC 14.2.0 Release; configure/build passed; CTest 1/1; прямые assertions 15/15. Clang 17 Release и GCC ASan+UBSan указаны в предыдущем отчёте, но в этой сессии не повторялись.

Будущие проверки: scanner (Unicode, длинные пути, overflow, inaccessible entries, symlinks/reparse points, циклы, изменяющееся дерево); copy engine (single/many-small/large/mixed, overwrite/conflict, partial file, disk full, access denied, sharing violation); cancel/resume; SHA-256 integrity; concurrency/deadlock/starvation/handles/memory; физические HDD/SATA SSD/NVMe/USB/network только при доступности; Shell context menu/clipboard/drop Copy-Move/fallback/disable/uninstall/bitness/elevation/Unicode/long paths/undo; Win10 22H2 с ESU status и текущая Win11 GA.

Сравнение с Explorer, FastCopy и Robocopy требует идентичного набора, устройств, файловой системы, состояния кэша и повторов, а также проверки хешей. Физических бенчмарков ещё нет.

### Additional hard-cap regression (2026-12-06)
- Configure minimum per-I/O buffer larger than the maximum total buffer budget.
- Expected: effective total budget must never exceed the configured maximum, including invalid-input fallback.
- Result: PASS; included in 16/16 assertions across GCC Release, Clang Release and GCC ASan+UBSan on Linux.


## Independent QA audit — 2026-12-07
- Audited remote source at main HEAD `b2e5c5f85703c0cd9903f19c3d62ef1faaf7ada8`; source review only.
- Root CMake defines `strategy_planner` and `workload_scanner`. A clean build of this exact complete repository snapshot was not run; previous 3-configuration scanner results are standalone-harness results only.
- Added issue #1 to track exact-root GCC/Clang builds and deterministic scanner error/race coverage.
- Scanner iterator increment failure recovery requires a deterministic seam/test. Current implementation records the error then clears it and continues; do not assume iterator validity or successful completion without proving behavior.
- ACL-denied directories, disappearing files, iterator increment errors and concurrent mutation: NOT TESTED.
- Win32 reparse-point branch, MSVC, Windows 10 22H2 and Windows 11 current GA: NOT TESTED.
- Current Windows 11 GA baseline per Microsoft Release Health (checked 2026-12-07): 26H2 build 26300.10075, KB5132057, revised 2026-11-19. 26H1 is separate device-scoped version, not the default existing-PC upgrade target.
- GitHub Actions Repository integrity run 47749369408 passed for audited HEAD; this does not compile or test ACE.
- Shell integration and physical-device benchmarks remain entirely untested.
