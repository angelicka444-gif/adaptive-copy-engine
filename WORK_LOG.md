# WORK LOG — ACE

## 2026-12-25 — Portable-only product decision

Владелец утвердил распространение ACE исключительно в portable-формате. Текущая поставка состоит из GUI/CLI EXE и portable ZIP. Сохранены SHA-256, GitHub Releases и управление Explorer integration из настроек самого приложения.

Текущая работа:
- удалить packaging scripts и workflow steps, относящиеся к созданию иных форматов поставки;
- убрать соответствующие файлы и устаревшие положения из активной документации;
- сохранить Explorer integration как отдельную функцию приложения;
- проверить README freshness, repository integrity, Rust CI и Windows package workflow на exact commit.

## Ранее опубликованные изменения

Проект переведён с C++/CMake на stable Rust/Cargo. Реализованы StrategyPlanner, scanner, CopyJob, GUI и CLI. Исторические решения и проверяемые состояния фиксируются в Git commit history.


## 2026-12-28 — GUI, hotkeys and Explorer hardening

- Реализовано удаление отдельных элементов очереди.
- GUI владеет JoinHandle worker: закрытие окна посылает cancel и ожидает cleanup; потеря канала/паника worker не оставляет вечный running.
- Hotkeys переведены с одной буквы на полный модификаторный chord; defaults Alt+C/Alt+V; поддерживаются Ctrl/Alt/Shift/Win и A–Z/0–9/F1–F24; настройки сохраняются в APPDATA.
- Opt-in Ctrl+C/Ctrl+V остаётся выключенным по умолчанию; обычные сочетания пересылаются активному приложению, когда файловое действие ACE не выполнено. При чтении выделения Explorer старый clipboard не очищается.
- Explorer background paste запускает реальный CopyJob. Реальные тесты добавлены в Windows desktop workflow: file-drop payload, Shell COM verbs, файл и вложенное дерево каталогов с проверкой содержимого.
- Registry ownership проверяет quoted executable и полную строку аргументов; сохраняет исходный путь portable EXE, удаляет только свои значения с ожидаемыми данными.
- Добавлены unit/regression tests для hotkey parsing, registry exact matching/relocation, worker panic and Windows RegisterHotKey lifecycle.
- Продуктовая версия повышена до 1.0.3. Релиз допускается только после exact-commit gates (fmt, Clippy, tests, Windows build, PE audit, screenshot, Explorer smoke); physical Win10/11 validation не подменяется hosted CI.


## 2026-12-28 — physical storage planning, layout containment and Alt+V

- Added a Windows device resolver that follows each path through its volume mount point to a volume GUID, obtains all physical disk extents, and queries storage bus/seek-penalty properties. Detection is fail-closed: inaccessible or ambiguous endpoints stay Unknown.
- Passed detected source and destination endpoints into the actual GUI copy executor and StrategyPlanner. Multi-extent IDs are compared as sets; partial overlaps do not get misclassified as either same or separate.
- Reworked strategy choice for network, same physical HDD/SSD, distinct HDD/SSD, metadata-heavy small-file work, removable flash, unknown types, and unknown topology. Queue depth, worker count and buffers remain bounded by configured CPU/memory limits.
- Added live-plan coverage proving caller-provided endpoints reach the executor, and expanded planner tests for multi-disk, overlapping and unknown identities.
- Wrapped the complete GUI page in two-axis scrolling, reduced minimum viewport size, added a queue-wide completion bar alongside per-file byte progress, and created a stress layout launch mode.
- Added retry/diagnostics for Alt+V CF_HDROP handling and a Windows test that injects the default Alt+V chord and expects a paste-result event.
- Changed the Windows screenshot step to open the layout stress mode and made screenshot outcome mandatory for portable release preparation and the final QA gate.
- Hosted Windows CI and Rust checks are still pending for the final exact commit; physical Windows 10/11 and real-device performance measurements remain separate and are not claimed here.

## 2026-12-28 — storage descriptor audit follow-up

- Re-audited the Windows DEVICE_SEEK_PENALTY_DESCRIPTOR parser against the Win32 structure layout: Version (DWORD), Size (DWORD), IncursSeekPenalty (BOOLEAN).
- Corrected the seek-penalty flag offset from byte 4 to byte 8. The earlier offset could interpret the low byte of Size as the flag and misclassify SATA SSD as HDD.
- Rejects failed, truncated and out-of-buffer responses as Unknown.
- Added deterministic parser tests for both Boolean values and truncated descriptors.
- Version advanced to 1.0.5; the v1.0.4 release remains available, while this correction is gated through a fresh exact-commit build and test workflow.

## 2026-12-28 — live whole-queue progress

- The whole-queue progress counter previously received per-file outcome events only after the parallel batch returned, so its bar stayed at zero during the copy.
- Added a completed-task counter to the live executor telemetry. It advances as each file copy attempt finishes, including per-file failures, and is delivered to the GUI immediately.
- The GUI consumes the monotonic counter without double-counting the summary outcome events; this makes the queue-wide progress bar move during execution, including for zero-byte files.
- Extended the executor observer test to assert intermediate completed-task updates and the final total.

## 2026-12-28 — remove horizontal GUI overflow
- Inspected the hosted GUI stress screenshot: the previous two-axis scroll area exposed a horizontal scrollbar and the long settings hint was clipped to the right.
- Changed the main viewport to vertical-only scrolling, stacked the queue and execution/results sections as full-width cards, and added wrapping labels for long settings, Explorer status, paths, planner details and results.
- Split the header into title and control rows so the settings/status buttons do not force the title line wider than the client area.

- The GUI stress screenshot now launches at 560×480 (minimum supported client width), not the standard 920×640 size, so the release gate exercises the narrowest supported layout.

## 2026-12-28 — end-to-end Alt+V verification
- Added a GUI-subsystem probe command that starts the actual HotkeyRuntime with default Alt+C/Alt+V, verifies both registrations, injects Alt+V with Win32 keybd_event, and waits for the real PasteResult event.
- Extended the Windows portable smoke after publishing a native CF_HDROP payload: invoke the hotkey probe and verify the returned file and directory paths match the clipboard contents.
- This validates the global hotkey dispatch path in addition to the pre-existing CF_HDROP read and Explorer background-paste smoke.

## 2026-12-28 — enforce narrow screenshot dimensions
- The Windows screenshot helper previously resized the stress window back to 920×640, overriding the compact initial window size. It now forces a 576×520 outer window (about 560 px client width).
- Updated screenshot validity bounds to 540×450 so the narrow-window capture is accepted without weakening the minimum supported client size.
- The Alt+V smoke helper now includes the probe's output-file diagnostic in its failure message.

## 2026-12-28 — Alt+V full GUI execution smoke
- Added a Windows probe that starts the actual AceApp hotkey runtime, waits for both default hotkeys to register, injects Alt+V, and then polls the same GUI event handler used during normal operation.
- The probe requires the PasteResult event to auto-start CopyJob, waits for the queue to finish, and writes the result report.
- Windows smoke verifies that the Alt+V-selected file and nested directory are copied to a dedicated destination and that both contents are unchanged.

## 2026-12-29 — v1.0.6 queue diagnostics, progress and strategy validation

- File outcomes now retain `io::ErrorKind`; the GUI explains common name conflicts/no-overwrite, access denials, missing paths, full storage, read-only media and unsupported operations while preserving the original OS diagnostic.
- Queue and result history use egui virtual row rendering; the stress fixture contains 5,000 queue entries and 5,000 result rows.
- Executor telemetry separates successful, failed and finalized outcomes. Cancelled work does not advance whole-queue progress. The GUI merges monotonic outcome counters and displays success/failure totals.
- Normal worker completion and channel disconnect share cleanup. A simulated worker panic regression verifies that the UI exits the stuck state and clears stale active/queued/current-file indicators.
- SATA SSD detection now requires the Windows SATA bus plus a valid no-seek-penalty property. Unknown bus types stay Unknown rather than being guessed as SATA.
- Planner regression matrix covers same/separate HDD, SATA SSD, NVMe, mixed SATA/NVMe, removable, HDD-to-removable, network and unknown endpoints; conflicting device labels for one physical ID select the conservative single queue.
- Source endpoint aggregation trims/sorts/deduplicates IDs and fails closed on mixed or unknown roots.
- Added a repeatable storage benchmark with alternating adaptive/control trials, copied-tree path/type/size/hash verification and CSV metrics. No speedup is claimed without measurements on real devices.
- Validation at this point: GitHub Actions Rust checks passed on Linux for format, Clippy, tests and release build; Windows exact-commit package QA remains the final hosted validation step. Physical device comparisons remain unrun and separate from CI.

## 2026-12-29 — interrupted I/O vs requested cancellation

- Progress accounting now distinguishes a genuine OS `Interrupted` I/O failure from a user-requested cancellation. Only an Interrupted result observed while the cancellation flag is set is excluded from completed/failed counts; otherwise it is retained as a failed file outcome. Added a deterministic classification regression test.

- Formatting for the cross-platform cancellation regression test is kept rustfmt-clean; README is updated in the same source push to satisfy the repository documentation gate.


## 2026-12-29 — CopyJob race, publication and fault-injection QA

- Hardened Windows source opening: ACE allows readers but denies new write/delete handles while the source is copied.
- Added an eight-thread same-destination race and a concurrent observer for complete-file-only publication.
- Added thread-local write fault injection for partial writes followed by StorageFull or BrokenPipe; tests assert cleanup and no overwrite.
- Added panic-unwind cleanup, Unix source-mutation detection, Windows junction rejection and a 64 KiB instrumented worker-buffer test on a 16 MiB sparse file.
- Physical unplug and abrupt process/power termination are not simulated. Drop cleanup is not a claim of cleanup after process kill; stale-temp recovery is not implemented.
- Exact-commit Windows and Rust CI results are pending.

- Windows CI confirmed the no-follow junction open is rejected with native ERROR_CANT_ACCESS_FILE (681) on hosted Windows. The regression now recognizes that OS result explicitly and continues to assert that no destination is created.


## 2026-12-29 — v1.0.8 Alt+V, completion feedback and responsive GUI

- Alt+V now restores the application, reports clipboard errors, opens the native destination-folder picker if the destination has not been configured, and starts CopyJob. CF_HDROP reading retries for about 550 ms to tolerate delayed/temporarily locked clipboard publication.
- If Alt+V occurs during an active copy, new paths are appended to the pending queue and start automatically after the active batch succeeds. If the active batch has errors, ACE does not silently retry; remaining entries stay in the queue and the status asks the user to review results.
- Successfully copied paths are removed from the pending queue. The final success/error summary is shown in the main status and the result history.
- Hotkey-started operations request taskbar attention and a completion/error sound, so the outcome is visible even while ACE is behind another window.
- Settings are split into task-specific Hotkeys and Explorer tabs. Queue has an always-visible scrollbar and drag scrolling. Main content is centered and width-capped on maximized/wide displays.
- Added GUI regression tests for unique queue addition, successful queue removal, visible final summary and completion notification flags.
- Exact-commit Linux/Windows CI and Windows portable Alt+V/screenshot smoke are pending.


## 2026-12-30 — Alt+V picker ordering and Windows notification link fix
- Folder selection after Alt+V is now deferred until after the GUI has processed restore/unminimize viewport commands. This avoids launching the native dialog while its owner window is still minimized/hidden.
- Replaced an unavailable generated windows-sys MessageBeep item with a small direct user32 binding; no additional crate is required.
- Added a regression test for deferred destination-picker scheduling.
- Exact-commit Windows/Linux Clippy, tests and package smoke are rerun.


## 2026-12-30 — v1.0.9 actual-window layout verification

- Inspected the Windows GUI screenshot from the v1.0.8 release; it exposed that the horizontal centering wrapper collapsed the cross-axis height of the nested ScrollArea. Only the header was visible.
- Replaced the horizontal spacer row with a centered top-down layout and full-height allocation for the 900 px capped content column.
- Strengthened Windows screenshot QA: verify meaningful panel pixels below the header, capture both minimum-width and maximized windows, and check the maximized card-content bounds are centered.
