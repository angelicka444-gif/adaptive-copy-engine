# ACE — дорожная карта Windows Desktop

## Обязательный продукт
- Per-user Windows x64 Setup EXE, ярлыки, Explorer registration, uninstall cleanup и безопасная upgrade/reinstall семантика.
- Stable Rust/Cargo, безопасное копирование файлов и рекурсивных каталогов.
- Русский GUI с очередью, прогрессом, отменой, конфликтами, ошибками и результатами по каждому файлу.
- Drag-and-drop файлов и каталогов.
- Windows Explorer context actions и вставка из file-drop clipboard, если сценарий безопасно реализован.
- Per-user Explorer integration управляется из настроек ACE; не затрагивать чужие записи.
- Основная доставка: per-user Setup EXE, ярлыки, Explorer registration, uninstall cleanup и upgrade/reinstall. Portable GUI/CLI EXE и ZIP — дополнительные варианты.

## Безопасность CopyJob
- No-overwrite по умолчанию.
- Эксклюзивный sibling temporary file, bounded streaming, flush/sync и атомарная публикация без перезаписи.
- Удалять только собственный временный файл; завершённые файлы сохранять при отмене.
- Fail-closed symlink/reparse handling и handle-bound операции; не заявлять TOCTOU-защиту без реализации и тестов.
- Unicode, длинные пути, пустые каталоги, fault injection, ошибки диска и отмена.

## GUI и Explorer
- Все операции с файлами выполняются вне UI thread.
- Проверить drag-and-drop, context commands, clipboard paste, безопасное quoting и владение HKCU registry entries.
- Документировать Windows 11 «Показать дополнительные параметры» для статических shell verbs.
- Реальные Windows 10/11 runtime проверки отдельно от hosted CI.

## Windows release pipeline
1. Windows x64 release build.
2. Немедленная загрузка QA-pending GUI/CLI EXE.
3. Независимые fmt, Clippy, Rust tests, PE audit, Explorer smoke, installer install/reinstall/uninstall smoke и GUI screenshot.
4. Portable ZIP и checksums только после обязательных gates.
5. GitHub Release содержит Setup EXE, инструкции, RELEASE-QA.txt и SHA256SUMS.txt; portable ZIP и отдельные GUI/CLI EXE публикуются дополнительно.
6. Проверить exact SHA, tag, список assets и фактическую доступность скачивания.

## Вне scope
Темы и polish, ACL/ADS и расширенные метаданные, pause/resume, auto-update, telemetry и глубокие benchmarks.
