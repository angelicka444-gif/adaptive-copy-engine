# Adaptive Copy Engine (ACE)

**ACE** — Windows x64-программа на stable Rust для копирования файлов и каталогов с GUI и CLI.

<!-- BEGIN AUTO-PRODUCT -->
## Версия и состав продукта

**Версия исходников:** `1.0.1` (единственный источник — корневой `Cargo.toml`).

- **GUI:** русскоязычное приложение на eframe/egui с выбором файлов и папок, очередью, запуском и отменой операций, прогрессом и результатами.
- **CLI:** отдельный консольный исполняемый файл `ace.exe`.
- **Движок:** библиотека Rust с CopyJob, сканированием и ограниченным параллельным копированием.
- **Windows Explorer:** предусмотрены команды контекстного меню для копирования выбранных файлов/папок и вставки в каталог.
- **Доставка:** Windows x64 EXE, portable ZIP и NSIS Setup публикуются через GitHub Actions при прохождении соответствующих проверок.

Статусы QA относятся только к конкретному commit и конкретному запуску Actions. Наличие функции в исходниках не означает, что она прошла runtime-проверку на реальном ПК. Hosted Windows CI не заменяет проверку совместимости на пользовательских Windows 10/11.
<!-- END AUTO-PRODUCT -->

<!-- BEGIN AUTO-RELEASE -->
## Последний релиз

**[ACE v1.0.1](https://github.com/angelicka444-gif/adaptive-copy-engine/releases/tag/v1.0.1)** · релиз · опубликован 2026-12-24

- [ACE-CLI-1.0.1-win-x64.exe](https://github.com/angelicka444-gif/adaptive-copy-engine/releases/download/v1.0.1/ACE-CLI-1.0.1-win-x64.exe) (0.29 MiB)
- [ACE-GUI-1.0.1-win-x64.exe](https://github.com/angelicka444-gif/adaptive-copy-engine/releases/download/v1.0.1/ACE-GUI-1.0.1-win-x64.exe) (12.54 MiB)
- [ACE-Portable-1.0.1-win-x64.zip](https://github.com/angelicka444-gif/adaptive-copy-engine/releases/download/v1.0.1/ACE-Portable-1.0.1-win-x64.zip) (5.47 MiB)
- [RELEASE-QA.txt](https://github.com/angelicka444-gif/adaptive-copy-engine/releases/download/v1.0.1/RELEASE-QA.txt) (0.00 MiB)
- [SHA256SUMS.txt](https://github.com/angelicka444-gif/adaptive-copy-engine/releases/download/v1.0.1/SHA256SUMS.txt) (0.00 MiB)

[Все релизы](https://github.com/angelicka444-gif/adaptive-copy-engine/releases)

<!-- END AUTO-RELEASE -->

## Скачать

Откройте [последний GitHub Release](https://github.com/angelicka444-gif/adaptive-copy-engine/releases/latest) и выберите подходящий файл:
- `ACE-GUI-…-win-x64.exe` — графическое приложение.
- `ACE-CLI-…-win-x64.exe` — консольная версия.
- `ACE-Portable-…-win-x64.zip` — portable-комплект.
- Setup EXE публикуется только если installer/Explorer smoke-test прошёл успешно.

## Документация проекта

- [Текущее состояние и ограничения](CURRENT_STATE.md)
- [История релизов](RELEASES.md)
- [Требования](REQUIREMENTS.md)
- [Тестирование и критерии QA](TESTING.md)
- [Дорожная карта](ROADMAP.md)
- [Правила для агентов](AGENTS.md)
- [Политика release pipeline](docs/RELEASE_PIPELINE_POLICY.md)
- [Версионирование](VERSIONING.md)
- [Changelog](CHANGELOG.md)

## Разработка и проверка

Исходный код и изменения ведутся в ветке `main`. Версия продукта задаётся только в `Cargo.toml`. После изменения кода, тестов, CI, конфигурации, ресурсов или установщика README обновляется в том же commit.

Проверка README автоматизирована: workflow сверяет версию с Cargo version, последний опубликованный Release и его реальные assets, а также требует изменения README вместе с изменениями продуктового кода. Несоответствие завершает проверку ошибкой — автоматизация не подменяет описание возможностей догадками.

Workflow Repository integrity отдельно тестирует и проверяет три допустимые формы даты в CURRENT_STATE.md: legacy-строку «Последняя актуализация», заголовок «Актуальный снимок на» и актуальный заголовок «Последняя актуализация: YYYY-MM-DD».

## Важные ограничения

- Результаты CI не являются доказательством работы на всех конфигурациях Windows.
- Не заявлять ускорение без сравнительных измерений на конкретном оборудовании.
- Неизвестная физическая топология накопителей не должна описываться как достоверно определённая.
- Лицензия проекта пока не выбрана; публичный репозиторий сам по себе не предоставляет лицензионных разрешений.

## License

Лицензия пока не выбрана.
