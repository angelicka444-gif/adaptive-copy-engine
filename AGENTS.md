# Инструкции для агентов ACE

## Продукт
ACE — Windows x64 desktop-приложение на stable Rust/Cargo с русским GUI, CLI и интеграцией Windows Explorer. Единственный формат распространения — portable: GUI EXE, CLI EXE, ZIP, QA report и SHA-256.

## Архитектура и безопасность
- Stable Rust/Cargo для продукта, тестов и developer tools. C++ остаётся legacy reference; не развивать.
- Safe file/tree copy, пустые каталоги, Unicode/длинные пути, bounded streaming, no-overwrite по умолчанию, per-file outcomes.
- Эксклюзивный sibling temp, flush/sync, атомарная no-overwrite публикация; удалять только собственный temp.
- Отмена не удаляет завершённые файлы и не оставляет частичные финальные файлы; источник не изменяется.
- Handle-/descriptor-bound операции и fail-closed symlink/reparse handling. Не заявлять TOCTOU-защиту без реализации и тестов.
- StrategyPlanner участвует в реальном пути копирования.
- GUI не блокируется файловыми операциями; drag-and-drop поддерживает файлы и каталоги.
- Explorer integration использует документированные shell/registry механизмы, безопасное quoting и только принадлежащие ACE HKCU записи. Не затрагивать чужие данные; никаких global hooks/injection.
- Explorer integration управляется из настроек ACE в профиле текущего пользователя.

## Portable release
- Канонический workflow: .github/workflows/desktop-package.yml.
- Windows x64 build, fmt, Clippy -D warnings, cargo test, PE audit и настоящий GUI screenshot.
- Публиковать portable ZIP, GUI EXE, CLI EXE, RELEASE-QA.txt и SHA256SUMS.txt только после обязательных portable QA gates.
- QA-pending binaries не называть проверенным релизом.
- README, CURRENT_STATE и соответствующие документы обновлять в том же commit при изменении продукта/CI.

## GitHub
- Перед работой читать актуальные main HEAD, открытые PR и точные Actions runs.
- Работать в main; перед записью повторно получить HEAD и использовать fast-forward update с expected SHA. Не force-push.
- Каждый продуктивный increment заканчивается удалённым commit с кодом/тестом/CI и проверкой, что remote HEAD равен SHA.
- Не ослаблять тесты, не обходить права и не выдавать старые CI результаты за текущие.
- Не заявлять завершение релиза, пока assets реально не перечислены и скачиваются.
