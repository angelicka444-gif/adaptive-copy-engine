# Текущее состояние ACE

> **Последняя актуализация: 2026-12-30.** Исходники на main — v1.0.9; результаты QA относятся только к точному commit и workflow run.

## Продукт и поставка
- ACE — Windows x64 desktop-приложение на stable Rust/Cargo с русским GUI и отдельным CLI.
- Распространение только portable: GUI EXE, CLI EXE и ZIP. Установщика нет.
- Explorer-интеграция per-user, настраивается внутри ACE и использует только собственные записи HKCU.

## GUI
- Очередь поддерживает добавление файлов/каталогов, drag-and-drop, удаление отдельной строки, запуск, отмену, прогресс, результаты и ошибки.
- Файловые операции выполняются вне UI thread.
- При закрытии окна запрашивается отмена и присоединяется рабочий поток; временные файлы CopyJob успевают пройти штатную очистку.
- При аварийном завершении worker интерфейс обнаруживает закрытие канала, снимает статус «В работе» и сообщает об ошибке.

## Горячие клавиши
- По умолчанию: Alt+C — добавление выделения Explorer в очередь; Alt+V — вставка списка файлов в выбранную папку назначения и запуск копирования.
- Сочетания редактируются: Ctrl/Alt/Shift/Win плюс буква, цифра или F1–F24. Настройки сохраняются в %APPDATA%\ACE\settings.ini.
- Опциональный перехват Ctrl+C/Ctrl+V отдельный и выключен по умолчанию.
- Регистрация — документированный RegisterHotKey; конфликты показываются, регистрации снимаются при выключении runtime. Alt+V и опциональный Ctrl+V повторяют чтение CF_HDROP до четырёх раз при кратковременной задержке и передают ошибку в GUI; при не-file clipboard исходное сочетание передаётся активному приложению. Поток горячих клавиш вызывает `Context::request_repaint()` после события, чтобы idle GUI сразу обработал очередь событий без периодического опроса.
- При отсутствии файлового контекста обычное сочетание передаётся активному приложению. Нет глобальных keyboard hooks или внедрения в процессы.

## Windows Explorer
- Статические shell verbs запускают ACE для выбранных файлов/каталогов; команда фона каталога читает CF_HDROP и автоматически запускает CopyJob.
- Буфер не очищается для получения выделения. Отсутствие нового clipboard sequence не переиспользует прежний список файлов.
- ACE сохраняет marker владельца и путь portable EXE. Сравнение команды и пути точное; удаляются только принадлежащие ACE значения с ожидаемыми данными.
- Windows workflow проверяет Shell COM verbs, CF_HDROP, пути с пробелами и фактическое копирование файла и вложенного файла каталога.

## Определение накопителей и StrategyPlanner
- GUI worker определяет source endpoint по всем выбранным путям, объединяет физические диски томов, отдельно определяет destination endpoint.
- Windows resolver использует volume mount point/volume GUID, IOCTL_VOLUME_GET_VOLUME_DISK_EXTENTS, StorageDeviceProperty и StorageDeviceSeekPenaltyProperty для распознавания HDD, SATA SSD, NVMe, съёмной flash и network endpoints.
- Множества физических дисков сравниваются как множества; частичное пересечение, неоднозначность или невозможность запроса оставляют топологию Unknown.
- Выбор включает same-HDD staged, same-device SSD bounded, independent read/write для отдельных устройств с HDD, NVMe/SATA pipeline, metadata path для многих мелких файлов, bounded network/removable и fail-safe single queue.
- Параллельность и буферы ограничены planner caps; реальные ускорения не заявляются без замеров на соответствующем ПК.

## Безопасность CopyJob
- Сохранить no-overwrite, bounded I/O, sibling temporary file, flush/sync, атомарную публикацию и fail-closed обработку опасных путей.
- Не заявлять защиту от TOCTOU без соответствующей реализации и тестов.
- Windows source handle разрешает совместное чтение, но запрещает новые write/delete handles на время копирования.
- Final name публикуется атомарным same-directory hard link и не заменяет существующую запись; требуется поддержка hard links на файловой системе назначения.
- CopyJob QA включает concurrent same-name race, complete-file visibility, StorageFull/BrokenPipe partial-write injection, panic-unwind cleanup, source mutation, Windows junction rejection, no-overwrite и измерение фактического размера рабочего буфера.
- Аварийный TerminateProcess, потеря питания или сбой ОС обходят Drop; очистка temp после такого события не гарантируется. Stale-temp recovery пока не реализовано.

## CopyJob safety QA expansion (2026-12-29)
- Added deterministic write-fault injection for partial writes followed by StorageFull or BrokenPipe; tests assert temp cleanup and preservation of a foreign destination.
- Eight concurrent writers race for one destination; exactly one may publish.
- A concurrent observer verifies that the public destination appears only with its complete expected length.
- Panic unwind is tested. Windows blocks concurrent source write/delete opens; Unix detects a length-changing source mutation before publication.
- Windows hosted CI creates a real directory junction and verifies reparse rejection.
- A 16 MiB sparse-file test instruments the real copy buffer and enforces a 64 KiB configured limit.
- Limitations: the injected errors are not a physical disk unplug; Drop does not execute after abrupt process kill or power loss, and stale-temp recovery is not yet implemented.

## Выпуск и ограничения проверки
- Канонический Windows workflow: .github/workflows/desktop-package.yml.
- Обязательные gates: fmt, Clippy -D warnings, Rust tests, Windows x64 build, PE audit, Explorer smoke и реальный GUI screenshot со стресс-компоновкой настроек/длинного содержимого.
- Portable ZIP, GUI/CLI EXE, RELEASE-QA.txt и SHA256SUMS.txt публикуются только после обязательных gates.
- Hosted Windows CI не заменяет физические runtime-испытания Windows 10 22H2 и Windows 11. Не заявлять поддержку конкретных пользовательских сборок без фактического тестирования.

## Win32 seek-penalty descriptor correction (v1.0.5 source)
- DEVICE_SEEK_PENALTY_DESCRIPTOR is read using its actual field order: Version at bytes 0–3, Size at bytes 4–7, IncursSeekPenalty at byte 8.
- The parser rejects results shorter than 9 bytes or larger than the fixed returned buffer.
- Unit tests cover both seek-penalty values and truncated descriptors.

## Live whole-queue progress
- The bounded executor publishes the number of tasks completed as each worker finishes. GUI queue progress uses this live monotonic count; it no longer waits for the entire batch's final report.

## GUI layout correction
- Main page uses vertical-only scrolling; queue and execution/result cards are full-width stacked sections. Long helper text, integration messages, source/destination paths and result rows use wrapped labels instead of expanding the content width.

- The Windows layout stress screenshot uses the minimum supported 560 px window width with settings open and long queue/result content.


## GUI: ошибки, большие очереди, прогресс и восстановление worker (2026-12-29)
- File outcomes сохраняют `io::ErrorKind`; GUI объясняет конфликты имён/no-overwrite, отказ в доступе, отсутствующие пути, заполненный накопитель, read-only media и неподдерживаемые операции, сохраняя исходное системное сообщение.
- Очередь и результаты используют виртуализированную прокрутку `show_rows`; stress fixture увеличен до 5 000 элементов в обеих коллекциях. Полный текст строки доступен при наведении.
- Живой прогресс считает завершённые успешные и неуспешные исходы. Отменённые задания не увеличивают счётчик обработанных; GUI объединяет монотонные счётчики worker и показывает успешные/неуспешные операции отдельно.
- Штатное завершение и disconnect используют общую очистку состояния интерфейса. При panic снимаются застрявшие текущий файл, активные worker и очередь; добавлен regression test.

## Storage classification, topology и воспроизводимые измерения (2026-12-29)
- SATA SSD определяется только когда Win32 сообщает SATA bus и корректный no-seek-penalty. Отсутствие seek penalty на неизвестной шине теперь остаётся Unknown, а не угадывает SATA SSD. Для NVMe/removable добавлены deterministic tests.
- Объединение нескольких source endpoints сортирует и удаляет дубликаты физических ID; смешанные типы и неизвестные источники переводят результат в fail-closed Unknown.
- Planner matrix покрывает same/separate HDD, SATA SSD, NVMe, mixed SATA/NVMe, removable, HDD→removable, network и Unknown; противоречивые типы одного физического ID переключаются на одну очередь.
- `examples/storage-benchmark.rs` добавляет чередующееся сравнение adaptive и conservative single-queue с проверкой копии по путям/длинам/hash и CSV. Физические замеры ещё не выполнены; ускорение не заявляется.


## GUI and hotkey improvements (v1.0.8)
- Alt+V restores ACE, opens the native destination picker when no valid destination has been selected, retries delayed CF_HDROP publication and starts CopyJob.
- Hotkey pastes arriving during an active copy are queued; after a successful active batch, the new batch starts automatically. Errors are not silently retried and stay in the pending queue for review.
- Successful files leave the pending queue; final summary is surfaced in primary status and results history.
- Hotkey-started copy requests taskbar attention and audible completion/error feedback.
- Queue scrollbar is always visible with drag scrolling. Settings are divided into Hotkeys and Explorer tabs.
- Main content is centered and width-capped on maximized displays, while narrow-window layout remains responsive.


### Alt+V window-restore and destination-picker follow-up
- The hotkey event restores/unminimizes ACE first. If no destination is configured, the native folder picker is deferred for two GUI frames so the restored owner window is ready before the dialog is shown.
- The audible success/error cue uses a direct Windows user32 MessageBeep binding, avoiding reliance on an unavailable windows-sys generated symbol.


## GUI viewport allocation correction (v1.0.9)
- A real Windows screenshot exposed a clipping bug in the centering wrapper: a horizontal parent collapsed the cross-axis height of the child ScrollArea, leaving only the header visible.
- Replaced the horizontal spacer row with a top-down centered layout that allocates the capped-width content at full available height.
- The Windows screenshot gate now checks for actual rendered panel content, captures the maximized window separately, and asserts that the visible card area is horizontally centered.
