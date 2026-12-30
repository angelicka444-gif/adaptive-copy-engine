## v1.0.9 — Centered GUI viewport regression fix (2026-12-30)

- Fixed the centered content wrapper: a horizontal layout collapsed the child viewport height and clipped the main page after its header.
- The main ScrollArea now sits inside a top-down centered layout with a full-height child allocation and a 900 px maximum content width.
- Windows GUI QA now verifies rendered panel pixels and saves a second maximized-window screenshot, checking that the visible card area is centered.

## v1.0.8 — Alt+V, completion feedback and responsive GUI (2026-12-29)

- Alt+V now restores the ACE window, reports clipboard errors, retries CF_HDROP for about 550 ms, and opens the destination-folder picker when no valid destination is selected.
- New hotkey paths arriving during an active copy are queued and processed automatically after the active batch completes successfully; failures stay visible for retry.
- Successfully copied files are removed from the pending queue. The final summary is shown in the primary status and the result history. Hotkey-started copies request taskbar attention and play an audible completion/error cue.
- Queue gets its own visible scrollbar and drag scrolling; settings are separated into Hotkeys and Explorer tabs.
- Main content is centered with a maximum width on wide/maximized windows, while preserving a responsive narrow layout.

## v1.0.7 — CopyJob safety and fault-injection regressions (2026-12-29)

- Windows source handles now allow readers while denying concurrent write/delete opens during copying.
- Added same-name concurrency, atomic visibility, partial-write/StorageFull/BrokenPipe injection, panic-unwind cleanup, source mutation, Windows junction and bounded-buffer regressions.
- Abrupt process termination and physical device disconnection remain outside deterministic hosted tests; stale-temp recovery is not claimed.

## v1.0.6 — GUI, прогресс очереди и адаптивная топология (2026-12-29)

- GUI показывает понятные причины конфликтов имён/no-overwrite, отказа в доступе, отсутствующего пути, нехватки места, read-only и неподдерживаемых операций; исходное сообщение ОС сохраняется для диагностики.
- Очередь и журнал результатов используют виртуализированную прокрутку; стресс-сценарий проверяет 5 000 элементов в каждой коллекции.
- Исправлен учёт прогресса: успешные и неуспешные задания учитываются отдельно, отменённые незавершённые задания не выдаются за обработанные.
- Восстановление GUI после disconnect/panic worker очищает устаревшие признаки активности и текущего файла; добавлен regression test.
- Определение SATA SSD требует подтверждённую SATA bus и корректное свойство seek penalty; неизвестная шина не угадывается как SATA.
- Добавлены тесты матрицы HDD/SATA/NVMe/removable/network/unknown, неоднозначной физической идентичности и многотомных source paths.
- Добавлен повторяемый storage benchmark с чередованием adaptive/control, проверкой целостности дерева и CSV. Ускорение не заявляется без замеров на реальных накопителях.

## v1.0.5 — исправление классификации SATA SSD/HDD (2026-12-28)

- Исправлено чтение DEVICE_SEEK_PENALTY_DESCRIPTOR: IncursSeekPenalty расположен после двух DWORD-полей Version и Size, на байте 8. Ранее чтение байта 4 могло ошибочно классифицировать SATA SSD как HDD.
- При неполном, неуспешном или выходящем за размер буфера ответе Windows тип остаётся Unknown; классификация не угадывается.
- Добавлены кроссплатформенные unit-тесты смещения поля и усечённого дескриптора.
- Исправлен общий прогресс очереди: счётчик обновляется при завершении каждого задания, а не только после окончания всей пачки.
- Это исправление уточняет реальную классификацию накопителя; алгоритм копирования не объявляет ускорение без измерений на оборудовании.

## v1.0.4 — определение накопителей, алгоритм и GUI (2026-12-28)

- Windows storage discovery: сопоставление путей с volume GUID и physical disk extents; определение HDD/SSD/NVMe/removable/network по системным storage properties. Неопределённые или частично пересекающиеся наборы дисков остаются Unknown.
- StrategyPlanner подключён к реальным endpoint-данным GUI: same-HDD, same-SSD, distinct HDD/SSD, NVMe/SATA pipeline, small-file metadata path и ограниченная сеть/съёмная память. Неизвестные данные переводят копирование в однопоточную ограниченную очередь.
- Жёсткий бюджет памяти соблюдается и при выделении буферов рабочих потоков.
- GUI: добавлена прокрутка всей области по вертикали и горизонтали; увеличен запас для малых окон; сделан layout stress mode для проверочного снимка.
- Прогресс: сохранён индикатор текущего файла и добавлен общий индикатор обработки файлов очереди.
- Alt+V: повторное чтение CF_HDROP при кратковременной недоступности буфера, видимая диагностика ошибки и сохранение передачи обычного сочетания активному приложению; добавлен Windows input-dispatch test.
- CI: снимок GUI с открытыми настройками и длинным содержимым стал обязательным release gate.

QA этого исходного изменения должен быть подтверждён workflow на точном commit; публикация релиза не считается завершённой только по наличию исходников.

## v1.0.3 — GUI, горячие клавиши и Explorer (2026-12-28)

- GUI: удаление отдельных элементов очереди; закрытие окна запрашивает отмену и ждёт завершения рабочего потока; аварийное завершение worker больше не оставляет интерфейс в бесконечном состоянии «В работе».
- Горячие клавиши: Alt+C / Alt+V по умолчанию; произвольные сочетания с Ctrl/Alt/Shift/Win и буквой, цифрой либо F1–F24; сохранение настроек и обнаружение конфликтов.
- Обычные сочетания передаются активному приложению, когда ACE не может выполнить файловое действие. Буфер обмена не очищается при неудачном чтении выделения Explorer.
- Explorer: фоновая вставка запускает CopyJob; владение shell-записями проверяется точным путём и аргументами, перенос portable-каталога учитывается, посторонние пользовательские значения не перезаписываются.
- Добавлены unit/regression tests для разбора hotkeys, владения Explorer-записями, завершения worker и Windows lifecycle RegisterHotKey.
- Windows package workflow дополнен smoke-тестом реального копирования файла и вложенного файла каталога через background paste. Hosted CI не сертифицирует физические Windows 10/11 устройства.

## v1.0.2 — Portable Windows release (2026-12-27)

- Completed Windows x64 Release build, Rust formatting, Clippy and test gates.
- Verified PE resources and GUI/console subsystem selection.
- Captured a real Windows GUI screenshot and smoke-tested portable Explorer integration.
- Prepared the portable ZIP, standalone GUI and CLI executables, QA report and SHA-256 checksums; official publication follows the merge to `main`.
- Reduced repeated per-file planning overhead in batch copy by reusing the worker's planned buffer budget.

## 2026-12-25 — Portable-only distribution
- Standardized ACE delivery on portable Windows x64 binaries and ZIP.
- Kept Explorer integration as an in-app, per-user feature.
- Release pipeline publishes GUI EXE, CLI EXE, portable ZIP, QA report and SHA-256.

# Changelog

## 2026-12-06 — Initial strategy-planner source import
- Imported portable C++17 planner, tests and engineering documentation into the permanent ACE repository.
- Independently rechecked GCC 14.2.0 Release: build passed, CTest 1/1, direct assertions 15/15.
- Clarified that project licensing is not selected; no LICENSE file was added.
- No Windows build, actual file copy engine, Explorer extension or physical-device benchmark is included.

## 2026-12-06 — Strict buffer-budget cap regression fix
- Fixed the planner so `max_buffer_budget_bytes` remains a hard upper bound even when `min_buffer_per_io_bytes` is configured higher.
- Applied the same clamp to invalid-workload fallback.
- Added regression coverage; 16/16 assertions pass under GCC Release, Clang Release and GCC ASan+UBSan on Linux.

## 2026-12-07 — Initial workload scanner increment
- Added ScanWorkload and WorkloadAccumulator in C++17.
- Added deterministic tests for recursive/non-recursive enumeration, exact byte/file counts, inclusive size thresholds, invalid threshold ordering, missing root, overflow without corrupting the prior summary, and symlink-cycle avoidance.
- Added Win32 FILE_ATTRIBUTE_REPARSE_POINT checks to skip junctions/reparse points; this branch is source-reviewed only and not Windows-tested.
- GCC 14.2 Release, Clang 17 Release, and GCC 14.2 Debug ASan+UBSan standalone scanner harness: build passed, CTest 1/1 in each configuration; 12 assertions passed, no compiler warnings in the final local harness build.
- The full repository CMake build was not executed in this environment. No Windows, access-denied ACL, disappearing-file race, or physical-device tests were performed.
- Not a product release; no licence decision was made.

## 2026-12-07 — Independent QA audit
- Audited the published scanner implementation, root CMake registration, test cases, status docs and Git history.
- Opened issue #1 for exact-root build validation and deterministic iterator/access/race failure testing.
- Added docs/QA_HANDOFF_2026-12-07.md with the verified HEAD, source blob SHAs, current Windows baseline and next-session acceptance criteria.
- Corrected PROJECT_STATUS.md: scanner is implemented; prior standalone harness results are not a full root-project build. The current environment could not resolve github.com for a local clone, so no build was claimed.
- GitHub Actions Repository integrity run 47749369408 passed; no compile/test workflow result was found for audited HEAD.
- No source code was changed, no binary/release/tag was produced, and no Windows/Shell/physical-device test was performed.

## v1.0.1 — Release candidate (2026-12-24; QA pending)

- GUI binary uses the Windows GUI subsystem; CLI remains a console application.
- GUI exposes the actual StrategyPlanner decision and rationale, host/workload inputs and live executor counters.
- Added Explorer context-menu integration controls and ownership-aware registry lifecycle.
- Added file-backed clipboard diagnostics for GUI-subsystem smoke tests.
- Centralized product versioning in Cargo.toml; setup, portable archive and release tags are derived from that value.
- Full Windows QA is pending; this entry is not a claim that the release passed.

## GUI layout follow-up — v1.0.5
- Убрана горизонтальная прокрутка главной страницы: длинные подписи в настройках, интеграции Explorer, плане копирования, путях и результатах переносятся по строкам.
- Очередь и выполнение/результаты разложены вертикально на полноширинные секции, чтобы содержимое не сжималось в две узкие колонки и не выталкивало элементы за пределы окна.
- Заголовок и управляющие элементы размещены отдельными строками; длинные результаты остаются доступны через вертикальную прокрутку.

- Layout stress screenshot is now captured at the minimum supported 560 px width; settings labels were shortened and wrapped to avoid forcing horizontal content growth.
