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
