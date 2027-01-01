# Adaptive Copy Engine (ACE)

**ACE** — Windows x64-программа на stable Rust для безопасного копирования файлов и каталогов с GUI и CLI.

<!-- BEGIN AUTO-PRODUCT -->
## Версия и состав продукта

**Версия исходников:** `1.0.9` (единственный источник — корневой `Cargo.toml`; QA нового исходного коммита проверяется отдельно).

- **GUI:** русскоязычное приложение на eframe/egui с выбором файлов и папок, очередью, удалением отдельных элементов, запуском и отменой операций, прогрессом текущего файла и живым счётчиком обработанных файлов всей очереди, обновляемым по мере завершения каждого задания, а также результатами. Очередь и журнал результатов используют виртуализированную прокрутку для больших наборов; строки длинных путей и ошибок сокращаются визуально, а полный текст доступен при наведении. Ошибки конфликтов, доступа, отсутствующих путей и нехватки места показывают понятную причину вместе с системной диагностикой. Интерфейс имеет вертикальную прокрутку; основная колонка ограничена шириной 900 px и центрируется на широких окнах, а на узких занимает доступную ширину; длинные подписи, настройки, пути и результаты переносятся по строкам; панель выбора файлов и папок также не использует переполняющую горизонтальную строку и не требуют горизонтальной прокрутки. Файловые операции выполняются вне UI-потока; при закрытии окна выполняется безопасная отмена и ожидание рабочего потока.
- **Горячие клавиши и уведомления:** Alt+C добавляет выделенные объекты Проводника; Alt+V запускает копирование, предлагает выбрать папку назначения, если она не задана, и сообщает о завершении через статус, сигнал и уведомление панели задач.
- **Адаптивный интерфейс:** настройки разделены на вкладки; очередь имеет отдельную видимую полосу прокрутки; основная область центрируется и ограничена по ширине на широких окнах.
- **Same-path safety:** попытка скопировать файл поверх самого себя завершается конфликтом без изменения исходных байтов; regression test проверяет отсутствие оставшегося временного файла.
- **CLI:** отдельный консольный исполняемый файл `ace.exe`.
- **Движок:** библиотека Rust с CopyJob, сканированием и ограниченным параллельным копированием. В GUI тип накопителя и физические диски определяются через Windows volume/disk APIs; StrategyPlanner выбирает bounded-стратегию по топологии, нагрузке и ресурсам; Windows integration-тест проверяет, что separate-NVMe план реально запускает четыре ограниченных worker-потока и общий индикатор обновляется в процессе работы; признак seek penalty читается из корректного поля Win32-дескриптора; SATA SSD определяется только при шине SATA и отсутствии seek penalty, а неизвестные bus type остаются Unknown, а тома открываются через `\\?\Volume{GUID}`; для volume GUID и буквенных томов добавлены regression tests; вспомогательный разбор компилируется только для Windows и тестов; добавлены проверки смещения и усечённых ответов. При неизвестной идентичности используется консервативная очередь. Выбор алгоритма сам по себе не является обещанием ускорения.
- **Горячие клавиши:** Alt+C и Alt+V включены по умолчанию; сочетания редактируются (Ctrl/Alt/Shift/Win + буква, цифра или F1–F24). Отдельная опция Ctrl+C / Ctrl+V по умолчанию выключена. Используется штатный RegisterHotKey, без глобальных hooks и внедрения в процессы; поток сочетаний будит GUI через `Context::request_repaint()`, поэтому idle-окно реагирует без постоянного опроса. Windows CI отдельно проверяет регистрацию и снятие временных F23/F24-сочетаний. Обычные сочетания передаются Windows, если файлового контекста ACE нет. События worker обрабатываются при следующем кадре GUI сразу после пробуждения. Alt+V повторяет чтение CF_HDROP при кратковременной задержке буфера и показывает диагностику, если список файлов не удалось получить; Windows release smoke нажимает зарегистрированное Alt+V при заполненном CF_HDROP и проверяет автоматический запуск очереди и копирование файла с вложенным каталогом; процессу выделяется до 45 секунд на CopyJob и cleanup.
- **Windows Explorer:** контекстные команды для выбранных файлов/папок и вставка в фон каталога из file-drop clipboard. Вставка запускает реальный CopyJob; Windows smoke проверяет скопированный файл, вложенную структуру папки и содержимое. Per-user интеграция управляется из настроек ACE; владение HKCU-записями проверяется по точному пути и команде, чужие значения сохраняются.
- **Доставка:** portable GUI/CLI EXE и ZIP.

Распакуйте portable ZIP в удобную папку и запускайте ace-gui.exe. Интеграция Explorer использует per-user настройки ACE. **Установщика и Setup EXE нет и не планируется:** ACE распространяется только как portable-комплект.

Windows QA отдельно проверяет регистрацию горячих клавиш, команды Shell и фактическое копирование файла и дерева каталогов через фоновую вставку. Статусы QA относятся только к конкретному commit и запуску Actions. Наличие функции в исходниках не означает, что она прошла runtime-проверку на реальном ПК. Hosted Windows CI не заменяет проверку совместимости на пользовательских Windows 10/11. GUI smoke сохраняет снимок при минимальной ширине 576×520 px и отдельный снимок развёрнутого окна; скрипт проверяет, что содержимое действительно отрисовано, а широкая колонка центрирована.
<!-- END AUTO-PRODUCT -->

<!-- BEGIN AUTO-RELEASE -->
## Последний релиз

**[ACE v1.0.9](https://github.com/angelicka444-gif/adaptive-copy-engine/releases/tag/v1.0.9)** · релиз · опубликован 2026-12-30

- [ACE-CLI-1.0.9-win-x64.exe](https://github.com/angelicka444-gif/adaptive-copy-engine/releases/download/v1.0.9/ACE-CLI-1.0.9-win-x64.exe) (0.31 MiB)
- [ACE-GUI-1.0.9-win-x64.exe](https://github.com/angelicka444-gif/adaptive-copy-engine/releases/download/v1.0.9/ACE-GUI-1.0.9-win-x64.exe) (12.73 MiB)
- [ACE-Portable-1.0.9-win-x64.zip](https://github.com/angelicka444-gif/adaptive-copy-engine/releases/download/v1.0.9/ACE-Portable-1.0.9-win-x64.zip) (5.56 MiB)
- [RELEASE-QA.txt](https://github.com/angelicka444-gif/adaptive-copy-engine/releases/download/v1.0.9/RELEASE-QA.txt) (0.00 MiB)
- [SHA256SUMS.txt](https://github.com/angelicka444-gif/adaptive-copy-engine/releases/download/v1.0.9/SHA256SUMS.txt) (0.00 MiB)

[Все релизы](https://github.com/angelicka444-gif/adaptive-copy-engine/releases)

<!-- END AUTO-RELEASE -->

## Скачать

Откройте [последний GitHub Release](https://github.com/angelicka444-gif/adaptive-copy-engine/releases/latest):

**Установка не требуется:** в ACE нет Setup EXE и инсталлятора. Скачайте portable ZIP, распакуйте его и запускайте GUI; Explorer-интеграция включается из настроек программы.
- `ACE-GUI-…-win-x64.exe` — графическое приложение.
- `ACE-CLI-…-win-x64.exe` — консольная версия.
- `ACE-Portable-…-win-x64.zip` — portable-комплект.

## Документация проекта

- [Текущее состояние и ограничения](CURRENT_STATE.md)
- [История релизов](RELEASES.md)
- [Требования](REQUIREMENTS.md)
- [Тестирование и критерии QA](TESTING.md) — включая пример воспроизводимого сравнения адаптивного плана с консервативной очередью.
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


Rust-код проходит CI-проверки `cargo fmt --all -- --check`, Clippy с `-D warnings` и `cargo test --all-targets`; сценарии тестирования накопителей описаны в [TESTING.md](TESTING.md).


The storage benchmark verifies copied file trees and records repeat runs; it reports measurements, not guaranteed speedups.


Storage-planner test coverage includes mixed device classes and ambiguous/unknown physical identity; the benchmark does not infer a speedup from the selected strategy.


Progress accounting also distinguishes user-requested cancellation from an unrelated OS `Interrupted` I/O error: only the former is excluded from completed/failed file totals.

The cancellation-classification regression test covers both `Interrupted` and ordinary I/O error kinds with and without the cancel flag.


CopyJob safety regression coverage for v1.0.7 includes concurrent same-name writers, complete-file-only publication, cancellation and panic cleanup, injected partial-write/StorageFull/BrokenPipe errors, source mutation, Windows writer exclusion junction/path-traversal rejection, no-overwrite behavior, and an instrumented 64 KiB worker-buffer test on a 16 MiB sparse file. These deterministic hosted tests do not simulate physically unplugging a disk or killing the process without unwind.

Windows-only path regressions also cover NTFS junctions both in a source parent and inside a copied directory tree, and reject drive-relative paths; the Windows source-handle test checks that both write and rename attempts are denied until the copy finishes.

The CopyJob regression test source is kept rustfmt-clean on both Linux and Windows targets; the source snapshot test also verifies that rename, not only write, is blocked while the Windows source handle is open.

Both 32 MiB and 16 MiB sparse-file CopyJob regression fixtures are formatted and exercised by the common Linux/Windows Rust CI matrix.

The atomic-publication observer uses clippy-clean let-chain guards and remains part of the Linux/Windows CI test matrix.

On Windows, the source-parent junction regression accepts both standard Rust I/O rejection kinds and the native ERROR_CANT_ACCESS_FILE response (681), while still requiring that no destination file is published.

The GUI's success/error notification uses the native Windows taskbar-attention signal plus an audible cue, while keeping the final summary visible in the main status area.

The source is rustfmt-checked on both Linux and Windows runners as part of the current commit's CI gate.

When Alt+V is pressed while ACE is minimized, it first restores the main window and only then opens the native destination-folder picker. This keeps the dialog attached to a visible owner window.
