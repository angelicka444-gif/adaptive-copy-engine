# Adaptive Copy Engine (ACE)

**ACE** — Windows x64-программа на stable Rust для безопасного копирования файлов и каталогов с GUI и CLI.

<!-- BEGIN AUTO-PRODUCT -->
## Версия и состав продукта

**Версия исходников:** `1.0.3` (единственный источник — корневой `Cargo.toml`).

- **GUI:** русскоязычное приложение на eframe/egui с выбором файлов и папок, очередью, запуском и отменой операций, прогрессом и результатами.
- **CLI:** отдельный консольный исполняемый файл `ace.exe`.
- **Движок:** библиотека Rust с CopyJob, сканированием и ограниченным параллельным копированием.
- **Windows Explorer:** контекстные команды для выбранных файлов/папок и вставки в каталог; интеграцией управляют из настроек ACE. Windows workflow проверяет реальные shell verbs и file-drop clipboard.
- **Установка:** per-user Windows x64 Setup EXE с ярлыками, Explorer registration и очисткой при удалении.
- **Дополнительно:** portable GUI/CLI EXE и ZIP.

Для обычной установки запустите `ACE-Setup-…-win-x64.exe`. Установщик работает для текущего пользователя, создаёт ярлык в меню «Пуск» и регистрирует команды Explorer. Portable ZIP остаётся альтернативой без установки.

Статусы QA относятся только к конкретному commit и запуску Actions. Наличие функции в исходниках не означает, что она прошла runtime-проверку на реальном ПК. Hosted Windows CI не заменяет проверку совместимости на пользовательских Windows 10/11.
<!-- END AUTO-PRODUCT -->

<!-- BEGIN AUTO-RELEASE -->
## Последний релиз

**[ACE v1.0.2](https://github.com/angelicka444-gif/adaptive-copy-engine/releases/tag/v1.0.2)** · релиз · опубликован 2026-12-27

- [ACE-CLI-1.0.2-win-x64.exe](https://github.com/angelicka444-gif/adaptive-copy-engine/releases/download/v1.0.2/ACE-CLI-1.0.2-win-x64.exe) (0.29 MiB)
- [ACE-GUI-1.0.2-win-x64.exe](https://github.com/angelicka444-gif/adaptive-copy-engine/releases/download/v1.0.2/ACE-GUI-1.0.2-win-x64.exe) (12.54 MiB)
- [ACE-Portable-1.0.2-win-x64.zip](https://github.com/angelicka444-gif/adaptive-copy-engine/releases/download/v1.0.2/ACE-Portable-1.0.2-win-x64.zip) (5.47 MiB)
- [RELEASE-QA.txt](https://github.com/angelicka444-gif/adaptive-copy-engine/releases/download/v1.0.2/RELEASE-QA.txt) (0.00 MiB)
- [SHA256SUMS.txt](https://github.com/angelicka444-gif/adaptive-copy-engine/releases/download/v1.0.2/SHA256SUMS.txt) (0.00 MiB)

[Все релизы](https://github.com/angelicka444-gif/adaptive-copy-engine/releases)

<!-- END AUTO-RELEASE -->

## Скачать

Откройте [последний GitHub Release](https://github.com/angelicka444-gif/adaptive-copy-engine/releases/latest):
- `ACE-Setup-…-win-x64.exe` — установщик для текущего пользователя Windows (основной вариант).
- `ACE-GUI-…-win-x64.exe` — графическое приложение без установки.
- `ACE-CLI-…-win-x64.exe` — консольная версия.
- `ACE-Portable-…-win-x64.zip` — portable-комплект.

## Документация проекта

- [Текущее состояние и ограничения](CURRENT_STATE.md)
- [История релизов](RELEASES.md)
- [Требования](REQUIREMENTS.md)
- [Тестирование и критерии QA](TESTING.md)
- [Дорожная карта](ROADMAP.md)
- [Правила для агентов](AGENTS.md)
- [Контекст проекта для агентов](AI_CONTEXT.md)
- [Политика portable release pipeline](docs/RELEASE_PIPELINE_POLICY.md)
- [Версионирование](VERSIONING.md)
- [Changelog](CHANGELOG.md)

## Разработка и проверка

Исходный код и изменения ведутся в ветке `main`. Версия продукта задаётся только в `Cargo.toml`. После изменения кода, тестов, CI, конфигурации и ресурсов README обновляется в том же commit.

Проверки документации автоматизированы: workflows сверяют README с версией и опубликованным Release, а Repository integrity запускает unit-тесты и проверяет допустимые форматы даты CURRENT_STATE.md.

## Важные ограничения

- Результаты CI не являются доказательством работы на всех конфигурациях Windows.
- Не заявлять ускорение без сравнительных измерений на конкретном оборудовании.
- Неизвестная физическая топология накопителей не должна описываться как достоверно определённая.
- Лицензия проекта пока не выбрана; публичный репозиторий сам по себе не предоставляет лицензионных разрешений.

## License

Лицензия пока не выбрана.
