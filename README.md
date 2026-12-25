# Adaptive Copy Engine (ACE)

**ACE** — Windows-программа на stable Rust для безопасного и адаптивного копирования файлов и каталогов.

> **Цель:** ACE v1.0.1 — полноценное Windows x64 desktop-приложение с GUI, интеграцией Windows Explorer и установщиком. CLI-only релиз не считается выполнением цели.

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

## Текущее состояние main

- В `main` находится реализация на stable Rust: GUI, CLI, CopyJob, ограниченное параллельное копирование, Windows Explorer integration и NSIS installer.
- Последний опубликованный GitHub Release и прямые ссылки на его файлы автоматически поддерживаются в блоке «Последний релиз» выше.
- Статусы проверок конкретной версии публикуются в `RELEASE-QA.txt` соответствующего релиза; не переносить результаты старых Actions runs на новый commit.
- Hosted Windows CI не доказывает runtime-совместимость на реальных Windows 10/11 компьютерах. Это ограничение необходимо указывать отдельно.
- Физическая топология дисков не определяется; для неизвестных устройств используется консервативный план. Не заявлять ускорение без сравнительных измерений.
- Продуктовая реализация — stable Rust. C++17 — legacy reference, новые функции на C++ не разрабатывать.

## Возможности

- Русскоязычная GUI для выбора источника и назначения, очереди, запуска/отмены, прогресса и результатов.
- Копирование файлов и деревьев каталогов, включая пустые каталоги; bounded streaming и ограниченное число worker threads.
- CLI для консольного использования.
- Drag-and-drop в GUI.
- Интеграция с Windows Explorer и per-user установщик NSIS; статус smoke/runtime QA см. выше.
- Глобальные сочетания клавиш Windows: независимые переключатели перехвата Ctrl+C/Ctrl+V и пользовательских сочетаний (по умолчанию Alt+C/Alt+V). Сочетания можно переназначить; занятые системой или другими приложениями комбинации показываются как неактивные. Настройки хранятся в `%APPDATA%\\ACE\\settings.ini`.

## Документация

- [Правила агентов](AGENTS.md)
- [Контекст восстановления](AI_CONTEXT.md)
- [Требования](REQUIREMENTS.md)
- [Текущее состояние](CURRENT_STATE.md)
- [Дорожная карта](ROADMAP.md)
- [Решения](DECISIONS.md)
- [Журнал работ](WORK_LOG.md)
- [Обязательные исправления GUI и Explorer от 24.12.2026](OWNER_ACCEPTANCE_2026-12-24.md)
- [Тестирование](TESTING.md)
- [Релизы](RELEASES.md)
- [Версионирование](VERSIONING.md)

## Обязательный workflow

- Разработка ведётся непосредственно в `main`. Новые ветки, PR и временные ветки запрещены; существующие ветки, кроме `main`, подлежат удалению при наличии соответствующего инструмента и доступа.
- После каждой правки исходников, тестов, CI, конфигурации, ресурсов, установщика, Explorer-интеграции или документации обновлять README и затронутую документацию в том же commit. После каждого опубликованного GitHub Release отдельный `release-readme.yml` автоматически обновляет блок `AUTO-RELEASE` в README на `main`.
- GitHub Actions публикует скриншоты и пакеты как workflow artifacts/Release assets; CI не создаёт ветки для публикации файлов. События `release.published`/`release.edited` и успешное завершение `Windows desktop package` запускают отдельную синхронизацию версии, даты и всех доступных ссылок на Release assets в README. Второй триггер нужен, потому что публикация релиза через `GITHUB_TOKEN` не запускает другие workflow по событию `release`.
- Проверки и публикацию описывать только по фактическим результатам. Не выдавать отменённые, ожидающие или локальные проверки за успешные.

## Принципы

1. Целостность данных прежде скорости.
2. Измерения вместо предположений.
3. Адаптивность должна быть объяснимой.
4. Проверки должны отражать реальные команды и окружения.
5. Не выдавать запланированное за реализованное.

## Сборка

Stable Rust + Cargo. Актуальные команды и результаты — в `TESTING.md`. Windows runtime поддержку заявлять только для реально протестированных конфигураций.

## License

Лицензия пока не выбрана. Публичность репозитория не означает разрешение на повторное использование кода.


## Публикация релиза при недоступности GitHub Releases
Если создать GitHub Release/tag невозможно, резервный способ — commit в `main` с релизными файлами в `releases/vX.Y.Z/` (Setup EXE, optional portable ZIP, release notes, SHA-256), с проверкой фактической загрузки и прямыми ссылками. Подробные правила и ограничения описаны в [AGENTS.md](AGENTS.md).


## Быстрая и отказоустойчивая публикация

Скомпилированные `ace-gui.exe` и `ace.exe` загружаются отдельным artifact сразу после Windows build — до GUI/installer/Explorer smoke tests. Провал installer smoke-test не блокирует выдачу portable ZIP: portable может быть опубликован независимо, а Setup EXE попадает в официальный релиз только после успешной проверки установки/удаления и Explorer registration. Сбой smoke сохраняется как отдельный QA-результат и не уничтожает уже собранные бинарники. Обязательные Rust quality gates и проверки целостности не обходятся. Полная обязательная политика: [docs/RELEASE_PIPELINE_POLICY.md](docs/RELEASE_PIPELINE_POLICY.md).


### Фактическая реализация release pipeline

Windows EXE загружаются отдельным artifact сразу после компиляции. Installer build и installer smoke выполняются как необязательные для portable доставки этапы. Portable ZIP и SHA-256 публикуются независимо при успешных fmt/Clippy/tests/build/PE audit; Setup EXE добавляется только при успешном installer smoke. Workflow прикладывает RELEASE-QA.txt с отдельными статусами.


## Скорость CI и повторное использование workflow

Для Windows-сборки используется один постоянный файл `.github/workflows/desktop-package.yml`; новые копии workflow для отдельных запусков не создаются. GitHub Actions запускает его повторно на новых событиях, а `Swatinem/rust-cache@v2` восстанавливает Cargo registry, git dependencies и build cache (`target/`). Это позволяет Cargo переиспользовать совместимые результаты между эфемерными hosted runners. Полная пересборка всё ещё возможна при несовместимом кэше или изменении зависимых crates/toolchain. Время подготовки CI, проверок, компиляции и загрузки EXE учитывается отдельно. Правило обязательно для агентов: [AGENTS.md](AGENTS.md) и [docs/RELEASE_PIPELINE_POLICY.md](docs/RELEASE_PIPELINE_POLICY.md).


## Разделение выдачи бинарников и QA

Сразу после успешной Windows x64 компиляции workflow загружает `ace-gui.exe` и `ace.exe` отдельным artifact `ACE-Windows-x64-Binaries-QA-PENDING-<SHA>` с явным `BUILD-STATUS.txt`. Этот artifact означает только «собран»: он не является официальным релизом и не считается прошедшим полный QA. Clippy, Rust tests, PE audit и GUI screenshot запускаются после загрузки и не могут лишить пользователя уже собранных EXE. Portable ZIP публикуется только при успешных fmt, Clippy, tests, build и PE audit. Setup попадает в официальный релиз только после успешного installer/Explorer smoke-test. Реальные результаты каждого run смотреть в RELEASE-QA.txt и Actions; подробности — [docs/RELEASE_PIPELINE_POLICY.md](docs/RELEASE_PIPELINE_POLICY.md).


Итоговый статус Actions остаётся честным: независимые QA steps продолжают работу после ошибок, но финальный mandatory-QA gate завершает run с failure при провале build/fmt/Clippy/tests/PE audit. Уже загруженный QA-pending EXE artifact при этом сохраняется.


### Отдельные EXE в GitHub Release

После прохождения обязательного portable QA официальный релиз содержит также отдельные файлы `ACE-GUI-<version>-win-x64.exe` и `ACE-CLI-<version>-win-x64.exe` наряду с portable ZIP. Их SHA-256 включены в `SHA256SUMS.txt`. Скачать: [GitHub Releases](https://github.com/angelicka444-gif/adaptive-copy-engine/releases).
