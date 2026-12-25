# Текущее состояние ACE

> **Последняя актуализация: 2026-12-25.** Это единственная текущая сводка; старые журналы отражают историю.

## Продукт и поставка
- ACE — Windows x64 desktop-приложение с русским GUI, CLI и интеграцией Windows Explorer.
- Единственный формат распространения — portable ZIP и отдельные EXE в GitHub Releases.
- Пользователь распаковывает архив и запускает приложение. Explorer-интеграция управляется из настроек ACE в HKCU.

## Код
- Stable Rust/Cargo; GUI: src/bin/ace-gui.rs, CLI: src/bin/ace.rs.
- CopyJob поддерживает файловые и рекурсивные операции; StrategyPlanner подключён к реальному пути копирования.
- Сохранить no-overwrite, bounded I/O, временный sibling-файл, атомарную публикацию и fail-closed обработку опасных путей.
- Не заявлять защиту от TOCTOU или поддержку ОС без соответствующих тестов.

## Выпуск
- Канонический Windows workflow: .github/workflows/desktop-package.yml.
- Обязательные gates: fmt, Clippy, Rust tests, Windows x64 build, PE audit и Explorer smoke.
- GUI screenshot — отдельный артефакт из реально запущенного ACE.
- Релизные assets: GUI EXE, CLI EXE, portable ZIP, RELEASE-QA.txt и SHA256SUMS.txt.
- QA-pending binaries не являются официальным релизом.

## Документация и ограничения
- README описывает portable-поставку.
- ROADMAP и REQUIREMENTS определяют текущий scope; WORK_LOG сохраняет историю.
- Hosted Windows CI не заменяет runtime-проверку на физических Windows 10/11.
