# ACE — дорожная карта portable Windows Desktop

## Обязательный продукт
- Stable Rust/Cargo, безопасное копирование файлов и рекурсивных каталогов.
- Русский GUI с очередью, прогрессом, отменой, конфликтами, ошибками и результатами по каждому файлу.
- Drag-and-drop файлов и каталогов.
- Windows Explorer context actions и вставка из file-drop clipboard, если сценарий безопасно реализован.
- Per-user Explorer integration управляется из настроек ACE; не затрагивать чужие записи.
- Только portable-доставка: GUI EXE, CLI EXE, portable ZIP, release notes, QA report и SHA-256.

## Безопасность CopyJob
- No-overwrite по умолчанию.
- Эксклюзивный sibling temporary file, bounded streaming, flush/sync и атомарная публикация без перезаписи.
- Удалять только собственный временный файл; завершённые файлы сохранять при отмене.
- Fail-closed symlink/reparse handling и handle-bound операции; не заявлять TOCTOU-защиту без реализации и тестов.
- Unicode, длинные пути, пустые каталоги, fault injection, ошибки диска и отмена.

## Реализовано в исходниках v1.0.5 (2026-12-28)
- GUI: удаление элементов очереди, завершение worker при закрытии окна и recovery после panic/disconnect.
- Hotkeys: пользовательские modifier chords, Alt+C/Alt+V defaults, опциональный Ctrl+C/V, сохранение настроек, conflict status и native shortcut fallback.
- Explorer: выбранные файлы/папки, folder-background paste с автоматическим стартом CopyJob, точное владение per-user registry values.
- Windows workflow выполняет реальную проверку background paste: копирует файл и вложенный файл каталога, сравнивает содержимое.
- Windows storage discovery подключено к реальному GUI planner/executor; типы, physical disk extents, многодисковые наборы и fail-safe Unknown используются при выборе bounded стратегии.
- GUI защищён от переполнения содержимого двухосевой прокруткой; прогресс отображается для текущего файла и всей очереди.
- Alt+V обрабатывает задержку CF_HDROP через retry и сообщает понятную ошибку вместо молчаливого отказа; добавлен Windows input-dispatch test.
- Layout stress screenshot и Windows smoke входят в release QA gates.
- Эти изменения считаются прошедшими QA только после успешных exact-commit checks; физический smoke на Windows 10/11 остаётся отдельной проверкой.

## GUI и Explorer
- Все операции с файлами выполняются вне UI thread.
- Проверить drag-and-drop, context commands, clipboard paste, безопасное quoting и владение HKCU registry entries.
- Документировать Windows 11 «Показать дополнительные параметры» для статических shell verbs.
- Реальные Windows 10/11 runtime проверки отдельно от hosted CI.

## Portable release pipeline
1. Windows x64 release build.
2. Немедленная загрузка QA-pending GUI/CLI EXE.
3. Независимые fmt, Clippy, Rust tests, PE audit, Explorer smoke и GUI screenshot.
4. Portable ZIP и checksums только после обязательных gates.
5. GitHub Release содержит GUI EXE, CLI EXE, portable ZIP, RELEASE-QA.txt и SHA256SUMS.txt.
6. Проверить exact SHA, tag, список assets и фактическую доступность скачивания.

## Вне scope
Темы и polish, ACL/ADS и расширенные метаданные, pause/resume, auto-update, telemetry и глубокие benchmarks.

## Storage discovery regression correction — v1.0.5
- Исправлено чтение Win32 seek-penalty descriptor: флаг берётся с byte offset 8 после двух DWORD header fields.
- Неполные ответы остаются Unknown; добавлены regression tests для SSD/HDD flag и truncated descriptor.


## Следующая QA-граница после исправлений 2026-12-29
- Source-level regression coverage теперь включает большую GUI-очередь (5 000 строк), понятные ошибки, worker panic recovery, outcome-based progress и комбинации storage classification/planner.
- `examples/storage-benchmark.rs` позволяет повторять сравнения adaptive/conservative на явно заданных реальных путях.
- До статуса hardware-validated остаётся exact-commit Windows CI, просмотр stress screenshot и запуск тестов на реальных same-HDD, separate HDD, SATA, NVMe, network и removable комбинациях. Фиксировать CSV и физические ID; ускорение не выводить только из выбранной стратегии.
