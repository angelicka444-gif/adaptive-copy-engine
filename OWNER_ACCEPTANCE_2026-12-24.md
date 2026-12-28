# ACE — критерии приёмки desktop

## Portable delivery
- GUI EXE и CLI EXE — Windows x64.
- Portable ZIP содержит оба EXE, README, CHANGELOG и VERSIONING.
- SHA256SUMS.txt соответствует фактическим бинарным файлам.
- Запуск из произвольной папки текущего пользователя не требует административных прав.
- Portable-комплект запускается из выбранной пользователем папки.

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


## Глобальные горячие клавиши
- Alt+C и Alt+V активны по умолчанию; пользовательские chords поддерживают Ctrl/Alt/Shift/Win плюс A–Z/0–9/F1–F24.
- Перехват Ctrl+C/Ctrl+V — отдельная опция, выключенная по умолчанию.
- Настройки сохраняются; одинаковые и конфликтующие сочетания явно показывают ошибку регистрации.
- Использовать RegisterHotKey, снимать регистрацию при выключении runtime; не использовать hooks/injection.
- Если ACE не может выполнить file action, обычное сочетание передаётся активному приложению.
- При закрытии GUI worker получает cancel и ожидается его безопасное завершение.

## Дополнительный Explorer QA
- Folder-background paste запускает реальное копирование, не только открывает окно ACE.
- Hosted smoke должен проверять физическое наличие и содержимое скопированного файла и вложенного файла папки.
- Владелец registry entry определяется exact command line и путём portable EXE; посторонние значения не удаляются.
