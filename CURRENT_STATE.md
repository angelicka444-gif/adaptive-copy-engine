# Текущее состояние ACE

> **Последняя актуализация: 2026-12-27.** Это единственная текущая сводка; старые журналы отражают историю.

## Продукт и поставка
- ACE — Windows x64 desktop-приложение с русским GUI, CLI и интеграцией Windows Explorer.
- Поставка: per-user Windows x64 Setup EXE с ярлыками, регистрацией Explorer и очисткой при удалении; portable ZIP и отдельные EXE остаются дополнительными вариантами.
- Setup устанавливает приложение без повышения прав в LocalAppData\\Programs, регистрирует только принадлежащие ACE HKCU-команды через само приложение и удаляет их при деинсталляции.

## Код
- Stable Rust/Cargo; GUI: src/bin/ace-gui.rs, CLI: src/bin/ace.rs.
- CopyJob поддерживает файловые и рекурсивные операции; StrategyPlanner подключён к реальному пути копирования.
- Сохранить no-overwrite, bounded I/O, временный sibling-файл, атомарную публикацию и fail-closed обработку опасных путей.
- Не заявлять защиту от TOCTOU или поддержку ОС без соответствующих тестов.

## Выпуск
- Installer: installer/ACE.iss (Inno Setup); Windows workflow настроен на проверку установки, повторной установки/обновления и удаления в тестовом профиле. До успешного exact-head workflow это не считается проверенным.
- Канонический Windows workflow: .github/workflows/desktop-package.yml.
- Обязательные gates: fmt, Clippy, Rust tests, Windows x64 build, PE audit и Explorer smoke.
- GUI screenshot — отдельный артефакт из реально запущенного ACE.
- Следующий релиз должен включать Setup EXE, инструкции, RELEASE-QA.txt и SHA256SUMS.txt; portable ZIP и GUI/CLI EXE остаются дополнительными assets.
- QA-pending binaries не являются официальным релизом.

## Документация и ограничения
- README описывает Setup как основной способ установки и portable-вариант как альтернативу.
- ROADMAP и REQUIREMENTS определяют текущий scope; WORK_LOG сохраняет историю.
- Hosted Windows CI не заменяет runtime-проверку на физических Windows 10/11.
