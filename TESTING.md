# Тестирование ACE

## Локальные Rust проверки
```powershell
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets
cargo build --release --bins
```

## Portable Windows acceptance
- Windows x64 GUI и CLI собираются из одного exact commit.
- PE audit проверяет GUI icon resource, GUI/CUI subsystem и version metadata.
- GUI запускается на hosted Windows runner; screenshot делается из реального окна приложения и загружается как отдельный artifact.
- Portable ZIP содержит GUI EXE, CLI EXE и актуальную документацию.
- SHA256SUMS.txt проверяется против фактических assets.
- QA report содержит exact commit и outcomes каждого gate.

## Explorer acceptance
- Контекстные команды файлов/каталогов и background paste проверяются отдельно.
- Проверяется quoting путей с пробелами и Unicode.
- Проверяется безопасное добавление/удаление только принадлежащих ACE HKCU entries; чужие registry data должны сохраняться.
- Нет global hooks или injection.

## CopyJob safety
Проверять no-overwrite race, temp lifecycle, partial writes, flush/publication, source mutation, symlink/reparse, TOCTOU, bounded memory, error handling, cancellation, Unicode, длинные пути, пустые каталоги и per-file outcomes.

### Automated CopyJob regressions (2026-12-29)
- Eight concurrent writers race for one name; exactly one must publish and the other seven must receive AlreadyExists.
- A concurrent observer checks the final destination is never visible with a partial length.
- Partial writes followed by StorageFull and BrokenPipe are injected at the write boundary; temporary files must be removed and existing destinations preserved.
- Panic-unwind cleanup, source mutation detection, Windows source write exclusion, and real Windows junction rejection are tested.
- A 16 MiB sparse file is copied while the actual worker buffer is instrumented and constrained to 64 KiB.

The injected StorageFull/BrokenPipe tests model failures at the filesystem-write boundary; hosted CI cannot physically unplug a disk. Drop cleanup is proven for cancellation, I/O errors and panic unwinding, not for TerminateProcess, power loss or OS crash. Stale temporary-file recovery after an unclean shutdown is not implemented.

Hosted Windows CI доказывает поведение только на runner. Он не подтверждает runtime совместимость физических Windows 10 22H2/Windows 11 устройств.


## Hotkeys and GUI worker lifecycle
- Unit tests cover defaults/migration, modifier parsing, invalid/duplicate combinations and canonical ordering.
- Windows-only test registers two unused global RegisterHotKey chords, drops runtime and verifies the IDs can be registered again.
- Verify opt-in Ctrl+C/Ctrl+V, duplicate/cross-action conflicts, release of held modifiers and fallback to ordinary app shortcuts when clipboard has no file list.
- Verify queue item removal while idle, cancellation and close-window worker join; unexpected worker channel disconnect must clear running state and show an error.

## Real Explorer background-paste execution
- Windows workflow invokes Shell COM file/folder verbs, publishes CF_HDROP and reads it through the ACE GUI binary.
- It runs the actual --probe-paste-here-execute path, which invokes the same app.start_copy() path as the Explorer background verb.
- Assert the target contains the selected file and nested file from the selected directory, then compare their contents.
- This is hosted Windows runner evidence; physical Windows 10/11 remain a separate check.


## Physical storage and strategy planner
- On Windows, resolve the source and destination volume GUIDs and enumerate every physical disk extent.
- Query storage bus type, removable-media property and seek-penalty property; verify that failed/unsupported queries produce Unknown rather than a guessed SSD/HDD classification.
- Exercise same-disk, disjoint-disk, multi-extent set equality, partial-overlap and missing-identity cases. Partial overlaps and unknown types must select the conservative single queue.
- Verify that source/destination endpoints passed by the GUI are the same endpoints used by the live StrategyPlanner plan and executor.
- Check queue depth, metadata-worker count and per-worker buffer allocation against the planner's configured caps. Do not infer speedup without measurements on the target hardware.

## GUI layout and progress
- The Windows screenshot run launches --ui-layout-self-test with settings open, long paths, 28 queue entries and 32 result rows.
- The GUI layout screenshot is a mandatory release gate. Inspect that vertical and horizontal scrollbars keep all content reachable within the window.
- Verify per-file byte progress and whole-queue completed/total file progress; failed files count as processed outcomes and cancelled pending files do not.

## Alt+V paste
- Verify Alt+V registration, then inject the default chord and assert a PasteResult reaches the GUI event channel.
- Verify CF_HDROP read retry, an explicit status on failure, and native Alt+V fallback when the clipboard does not contain file paths.
- Verify a valid file-drop clipboard adds files and starts the copy using the selected destination directory. When no valid destination is configured, Alt+V must restore the main window first, then show the native folder picker and start after selection.
- If a paste arrives while another copy is active, verify it is queued and begins automatically after the current successful batch; verify errors are not silently retried.
- Verify hotkey-started completion shows the final summary in the primary status, removes completed files from the pending queue, requests taskbar attention and plays a completion/error cue.

## Win32 storage descriptor field layout
- Validate DEVICE_SEEK_PENALTY_DESCRIPTOR as two 32-bit header fields followed by the Boolean flag at byte offset 8.
- The low byte of Size must never be treated as IncursSeekPenalty.
- Test the parser with Size=9 and flag false/true, and verify truncated descriptors yield Unknown.
- On actual Windows hardware, compare detected SATA SSD/HDD type against Device Manager/drive model and confirm a failed IOCTL leaves the endpoint Unknown.

## Live queue progress
- Observe executor telemetry during a multi-file copy and verify completed_tasks increases before the whole batch returns.
- Verify the final count equals the number of attempted file tasks, failure outcomes are included as processed tasks, and the GUI never moves the displayed count backwards when parallel worker events arrive out of order.

## GUI narrow-window and overflow regression
- Run the GUI stress screenshot with settings open, long help text, destination path, 28 queue entries and 32 long result lines.
- Confirm no horizontal scrollbar is needed; all content wraps within the client width and remains reachable by vertical scrolling. The queue also has its own always-visible draggable scrollbar.
- Verify queue and execution/results cards remain full width at the minimum supported window size, are centered and width-capped on wide screens, and status/action controls do not push past the right edge.

## GUI minimum-width screenshot
- The layout stress launch must open at 560×480 logical pixels, the minimum supported width, with settings expanded and long test content loaded. The screenshot check must reject a window that shows only the header and verify that panel surfaces are rendered below it.
- Verify that all labels wrap, controls remain inside the client width, and there is no horizontal scrollbar; long pages remain reachable through vertical scrolling.

## Alt+V global hotkey + CF_HDROP end-to-end
- Create a native CF_HDROP clipboard payload containing one file and one directory.
- Start the GUI-subsystem Alt+V probe, verify that both default hotkeys are registered, inject Alt+V, and require a PasteResult event before timeout.
- Assert that the PasteResult contains both the exact selected file path and directory path from CF_HDROP. A clipboard-only read probe is not sufficient for this acceptance test.

- The capture script itself sets the narrow stress window to 576×520 outer pixels; screenshot width must be at least 540 px and height at least 450 px. It must also maximize the window, capture a second image, and verify that the rendered content column is centered within the maximized viewport.

- The full Alt+V smoke must use the GUI event handler itself: PasteResult adds the clipboard paths to the queue and starts the copy. Verify a separate destination receives the selected file and nested directory with identical contents.


## Воспроизводимое сравнение скорости накопителей

В проект добавлен benchmark без дополнительных crates: `examples/storage-benchmark.rs`. Он копирует один и тот же неизменяемый каталог на реальные указанные пути, чередует порядок adaptive/control по повторам и сравнивает результат с консервативной однопоточной очередью. Перед замером каждая копия проверяется по относительным путям, типам объектов, длинам и потоковому FNV-1a hash; CSV фиксирует длительность, MiB/s, число файлов, выбранную стратегию, глубину очереди и число потоков.

Запуск из PowerShell в корне репозитория:

```powershell
cargo run --release --example storage-benchmark -- "D:\\Dataset" "E:\\ACE-Bench" nvme disk:0 sata disk:1 5
```

Аргументы: исходный каталог, папка для результатов, тип и ID физического диска источника, тип и ID назначения, число повторов (1–20; по умолчанию 5). Типы: `hdd`, `sata`, `nvme`, `removable`, `network`, `unknown`; неизвестный ID задаётся как `-`. Типы и ID следует переносить из фактической диагностики ACE; нельзя подставлять профиль, не соответствующий реальным путям. CSV сохраняется в отдельной папке `ace-benchmark-*`.

Контрольный режим использует Unknown endpoints и консервативную очередь, adaptive использует указанный профиль на тех же физических путях. Порядок прогонов чередуется. Benchmark не очищает системный файловый кэш и не заявляет ускорение: для выводов нужны несколько повторов на каждом реальном сочетании накопителей, одинаковое состояние фоновой нагрузки и интерпретация результатов именно на этом ПК. Hosted CI не заменяет тест на реальных HDD/SATA/NVMe/сетевых/съёмных устройствах.
