# Инструкции для ИИ-агентов и разработчиков ACE

## Текущая обязательная цель владельца (2026-12-11)
ACE v1.0.0 должен быть выпущен не позднее 2026-12-31 как Windows x64 desktop app. **GUI, Explorer integration и installer обязательны; CLI-only не засчитывается.**
- GUI: русский интерфейс, источник/назначение, очередь, запуск/отмена, прогресс, per-file results, конфликты/ошибки, summary, drag-and-drop.
- Explorer: контекстное меню на файлах/папках и команда вставки на фоне папки из file-drop clipboard; безопасное quoting; документированные shell/registry механизмы; никаких global hooks/injection. Static verbs допустимы для v1.0.
- Installer: per-user Windows x64 Setup EXE, shortcuts, Explorer registration, полноценный uninstall и проверка upgrade/reinstall.
- Дата является жёсткой целью, но не гарантией внешней среды. Не фабриковать CI и runtime evidence; не выпускать известный data-loss дефект.

## Правило каждого продуктивного запуска — публикация в GitHub
1. Каждый запуск, в котором сделан код/тест/CI прогресс, заканчивается реальным удалённым GitHub commit.
2. Проверить, что remote branch HEAD совпадает с опубликованным SHA; немедленно создать/обновить PR и дать точную ссылку.
3. Не оставлять изменения только в локальном workspace, памяти агента или отчёте. No report-only / docs-only runs.
4. Если shell git/DNS недоступен, использовать GitHub Git Data API (blob → tree → commit → update ref) или Contents API. Получать свежий HEAD и не делать force-push.
5. Сливать завершённые вертикальные срезы после exact-head CI + acceptance tests; не оставлять зелёную завершённую работу в Draft. Следующий срез начинать от свежего main.
6. Два ежедневных прохода идут последовательно: утренний — главный исполнитель; дневной — review/fix и следующий distinct slice. Не писать конкурирующие изменения.

## Разработка
- Product/test code — только stable Rust/Cargo. C++17 остаётся временным legacy reference, не развивать его. Минимальный документированный unsafe для Windows API допускается только локально и с тестами; никакого C++/C ABI/FFI.
- Сначала Rust CopyJob с no-overwrite, sibling temp, bounded I/O, TOCTOU/reparse safety, cancellation и tests; затем GUI; затем Explorer; затем installer.
- Проверки: cargo fmt, Clippy -D warnings, cargo test, release build Linux/Windows по применимости. Проверять exact SHA и реальные логи; не ослаблять tests.
- Для GUI файловые операции должны выполняться вне UI thread.
- Не делать широких process audits и docs-only commits. Оптимизировать процесс только при конкретной повторяющейся потере, обнаруженной во время работы.
- Optional polish, advanced metadata/ACL/ADS, pause/resume, telemetry, extensive benchmarks и auto-update можно перенести после v1.0. GUI, Explorer, installer и data-safety нельзя выкинуть из scope.

## Безопасность и честность
- Никогда не перезаписывать существующее назначение по умолчанию, не менять источник, не публиковать частично записанный файл под финальным именем.
- Не следовать symlink/reparse points непреднамеренно; bounded memory; no false success.
- Не выдавать hosted Windows CI за реальные проверки Windows 10/11 Explorer runtime.
- Не заявлять, что release готов, пока скачиваемый Setup EXE и tag реально существуют.
- Не добавлять секреты, личные данные и закрытые пользовательские файлы в публичный репозиторий.
- Лицензия не выбрана; не добавлять самовольно MIT/GPL.
- Владелец не должен получать рутинные вопросы; самостоятельно решать обычные технические задачи, эскалировать только супер-критическую блокировку.
