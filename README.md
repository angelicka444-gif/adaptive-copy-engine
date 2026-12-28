# Adaptive Copy Engine (ACE)

**ACE** — Windows x64-программа на stable Rust для безопасного копирования файлов и каталогов с GUI и CLI.

<!-- BEGIN AUTO-PRODUCT -->
## Версия и состав продукта

**Версия исходников:** `1.0.3` (единственный источник — корневой `Cargo.toml`).

- **GUI:** русскоязычное приложение на eframe/egui с выбором файлов и папок, очередью, удалением отдельных элементов, запуском и отменой операций, прогрессом и результатами. Файловые операции выполняются вне UI-потока; при закрытии окна выполняется безопасная отмена и ожидание рабочего потока.
- **CLI:** отдельный консольный исполняемый файл `ace.exe`.
- **Движок:** библиотека Rust с CopyJob, сканированием и ограниченным параллельным копированием.
- **Горячие клавиши:** Alt+C и Alt+V включены по умолчанию; сочетания редактируются (Ctrl/Alt/Shift/Win + буква, цифра или F1–F24). Отдельная опция Ctrl+C / Ctrl+V по умолчанию выключена. Используется штатный RegisterHotKey, без глобальных hooks и внедрения в процессы; поток сочетаний будит GUI через `Context::request_repaint()`, поэтому idle-окно реагирует без постоянного опроса. Windows CI отдельно проверяет регистрацию и снятие временных F23/F24-сочетаний. Обычные сочетания передаются Windows, если файлового контекста ACE нет. События worker обрабатываются при следующем кадре GUI сразу после пробуждения.
- **Windows Explorer:** контекстные команды для выбранных файлов/папок и вставка в фон каталога из file-drop clipboard. Вставка запускает реальный CopyJob; Windows smoke проверяет скопированный файл, вложенную структуру папки и содержимое. Per-user интеграция управляется из настроек ACE; владение HKCU-записями проверяется по точному пути и команде, чужие значения сохраняются.
- **Доставка:** portable GUI/CLI EXE и ZIP.

Распакуйте portable ZIP в удобную папку и запускайте ace-gui.exe. Интеграция Explorer использует per-user настройки ACE.

Windows QA отдельно проверяет регистрацию горячих клавиш, команды Shell и фактическое копирование файла и дерева каталогов через фоновую вставку. Статусы QA относятся только к конкретному commit и запуску Actions. Наличие функции в исходниках не означает, что она прошла runtime-проверку на реальном ПК. Hosted Windows CI не заменяет проверку совместимости на пользовательских Windows 10/11.
<!-- END AUTO-PRODUCT -->

<!-- BEGIN AUTO-RELEASE -->
## Последний релиз

**[ACE v1.0.3](https://github.com/angelicka444-gif/adaptive-copy-engine/releases/tag/v1.0.3)** · релиз · опубликован 2026-12-28

- [ACE-CLI-1.0.3-win-x64.exe](https://github.com/angelicka444-gif/adaptive-copy-engine/releases/download/v1.0.3/ACE-CLI-1.0.3-win-x64.exe) (0.29 MiB)
- [ACE-GUI-1.0.3-win-x64.exe](https://github.com/angelicka444-gif/adaptive-copy-engine/releases/download/v1.0.3/ACE-GUI-1.0.3-win-x64.exe) (12.59 MiB)
- [ACE-Portable-1.0.3-win-x64.zip](https://github.com/angelicka444-gif/adaptive-copy-engine/releases/download/v1.0.3/ACE-Portable-1.0.3-win-x64.zip) (5.49 MiB)
- [RELEASE-QA.txt](https://github.com/angelicka444-gif/adaptive-copy-engine/releases/download/v1.0.3/RELEASE-QA.txt) (0.00 MiB)
- [SHA256SUMS.txt](https://github.com/angelicka444-gif/adaptive-copy-engine/releases/download/v1.0.3/SHA256SUMS.txt) (0.00 MiB)

[Все релизы](https://github.com/angelicka444-gif/adaptive-copy-engine/releases)

<!-- END AUTO-RELEASE -->

## Скачать

Откройте [последний GitHub Release](https://github.com/angelicka444-gif/adaptive-copy-engine/releases/latest):
- `ACE-GUI-…-win-x64.exe` — графическое приложение.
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
