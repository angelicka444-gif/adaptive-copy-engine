# История релизов ACE
Бинарных релизов пока нет.

## v1.0.0 — цель 2026-12-31 (ещё не опубликован)
Обязательный состав:
- Windows x64 desktop GUI (Russian UI).
- Safe single-file and recursive directory copy.
- Windows Explorer file/folder context actions, folder-background paste action and drag/drop into GUI.
- Windows x64 Setup EXE with shell registration and clean uninstall/upgrade.
- Rust/Cargo CI, tests, README, release notes, exact commit and SHA-256.
- CLI may be included as an auxiliary tool; CLI-only is not an acceptable release.

## Правила выпуска
Для каждого фактического релиза фиксировать tag/SHA, дату, версии Windows реально проверенные, изменения, известные ограничения, команды сборки, test evidence и SHA-256 опубликованных файлов. Не создавать tag/release и не публиковать бинарники до воспроизводимой сборки и обязательных проверок. Hosted Windows CI не является доказательством Windows 10/11 Explorer runtime.
