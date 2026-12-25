# ACE — критерии приёмки desktop

## Portable delivery
- GUI EXE и CLI EXE — Windows x64.
- Portable ZIP содержит оба EXE, README, CHANGELOG и VERSIONING.
- SHA256SUMS.txt соответствует фактическим бинарным файлам.
- Запуск из произвольной папки текущего пользователя не требует административных прав.
- Продукт не создаёт системных компонентов запуска и не требует установки.

## GUI
- Русский интерфейс, источник/назначение, очередь, запуск/отмена, прогресс, конфликты, ошибки, per-file outcomes и итог.
- Drag-and-drop файлов и каталогов.
- Файловые операции не блокируют UI thread.
- Реальный screenshot работающего приложения прикладывается отдельным Actions artifact.

## Explorer
- Контекстные команды для файлов и каталогов.
- Background paste из file-drop clipboard, если поддерживается безопасно.
- Только документированные механизмы; безопасное quoting; отсутствие global hooks/injection.
- Настройки ACE умеют добавлять и удалять только принадлежащие ACE per-user registry entries.
- Чужие значения, ключи и поддеревья сохраняются.

## Copy safety
- No-overwrite by default, sibling temp, bounded streaming, flush/sync и атомарная no-overwrite publication.
- Отмена и ошибки не оставляют частичный финальный файл.
- Источник не изменяется; очищается только собственный temp.
- Symlink/reparse и path-race гарантии подтверждены отдельными тестами; неподтверждённые гарантии не заявляются.

## Release gate
Portable release допускается только после fmt, Clippy -D warnings, Rust tests, Windows x64 build и PE audit. Проверить exact commit SHA, tag, список assets и их скачивание. Hosted CI не заменяет физические Windows 10/11 runtime испытания.
