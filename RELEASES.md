# История релизов ACE

## v1.0.1 — опубликованный GitHub Release

- Страница: https://github.com/angelicka444-gif/adaptive-copy-engine/releases/tag/v1.0.1
- Опубликован: 2026-12-24.
- Release API проверен 2026-12-25; доступны пять assets:
  - `ACE-GUI-1.0.1-win-x64.exe`
  - `ACE-CLI-1.0.1-win-x64.exe`
  - `ACE-Portable-1.0.1-win-x64.zip`
  - `RELEASE-QA.txt`
  - `SHA256SUMS.txt`
- Тег релиза привязан к commit `50025a57b7a486f03b3aa5755d1b3fbd1dfc691e`.
- Состав файлов и QA-статусы проверять по самой странице релиза и RELEASE-QA.txt, не переносить их на более поздние commits.

## v1.0.0 — прежний временный пакет, не официальный релиз

В декабре 2026 существовали временные файлы старого snapshot. Они не являются официальным GitHub Release и не должны предлагаться как актуальная версия.

## Правила выпуска

- Единый источник SemVer — `[package].version` в корневом `Cargo.toml`.
- Для каждого релиза фиксировать tag/SHA, дату, фактические assets, SHA-256 и результаты QA.
- Hosted Windows CI не является доказательством работы на реальном пользовательском Windows 10/11.
- Подробная политика: [docs/RELEASE_PIPELINE_POLICY.md](docs/RELEASE_PIPELINE_POLICY.md).
- Автоматический блок последнего релиза в README сверяется с GitHub Release API workflow `.github/workflows/release-readme.yml`.
