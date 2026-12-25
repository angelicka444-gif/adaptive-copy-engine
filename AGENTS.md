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

## Обязательная политика веток (приоритет над прежними правилами)
- Работать исключительно в ветке `main`. Никогда и ни при каких обстоятельствах не создавать новые ветки, PR или временные ветки.
- Все изменения публиковать непосредственно в `main` отдельными осмысленными commits; перед записью всегда получать актуальный HEAD и проверять, что он не изменился.
- Не использовать обходы запрета через GitHub API, CI, автоматизации или сторонние инструменты.
- Удалить все существующие ветки репозитория, кроме `main`, когда доступна операция удаления и это не затрагивает защищённую/активно используемую ветку. Если средство удаления веток недоступно, честно указать это; не имитировать удаление.
- После каждого изменения кода, тестов, CI/workflows, конфигурации, интеграции или документации обязательно обновлять README и соответствующие документы в том же commit/срезе. README должен отражать фактическое состояние.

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


## Резервная публикация релиза через commit
- Если GitHub Releases/tag или доступный механизм создания GitHub Release недоступен, запрещено прекращать публикацию только из-за этого ограничения.
- В таком случае опубликовать релиз непосредственно в репозитории обычным commit в `main`: создать каталог `releases/vX.Y.Z/` и добавить туда доступные релизные материалы — Windows x64 Setup EXE, optional portable ZIP, release notes и SHA-256 checksums. При необходимости добавить в README прямые ссылки на эти файлы.
- Сначала проверить ограничения GitHub на размер файлов и фактическую возможность загрузки. Не подменять бинарные файлы текстовыми заглушками, workflow-ссылками или несуществующими путями. Если отдельный файл не помещается в GitHub commit из-за лимита, опубликовать через commit все реально помещающиеся материалы и явно указать, какой именно бинарный файл заблокирован и почему; не заявлять его опубликованным.
- После commit проверить remote SHA и доступность каждого добавленного файла по GitHub URL. В отчёте прямо назвать такой способ «резервная публикация через commit в main», а не «GitHub Release».


## Обязательная политика быстрой публикации и независимых smoke-тестов

Все агенты обязаны соблюдать [docs/RELEASE_PIPELINE_POLICY.md](docs/RELEASE_PIPELINE_POLICY.md). Сразу после успешной Windows Rust build загрузить EXE отдельным artifact; не ждать installer/Explorer smoke. Smoke-test не должен блокировать выдачу portable binary или portable release. Setup EXE включать в официальный релиз только после успешного installer smoke-test. При провале smoke публиковать допустимый portable package, сохранять Setup как диагностический artifact и явно сообщать статус. Политика обязательна для всех будущих агентов и изменений CI.


## Постоянный workflow и быстрые повторные сборки — обязательное правило

- Использовать существующий `.github/workflows/desktop-package.yml` как единственный канонический Windows package workflow. Не создавать копии workflow на каждый коммит, релиз, smoke-test или повторный запуск.
- Повторно запускать существующий workflow через его триггеры или `workflow_dispatch`; новые workflow-файлы создавать только при доказанной необходимости отдельного независимого процесса.
- Для Windows/MSVC включён `Swatinem/rust-cache@v2`: сохранять Cargo registry, git dependencies и `target/` между hosted runner jobs через устойчивый shared key. Не удалять эту настройку без измерений и документированного обоснования.
- Помнить, что hosted runner одноразовый: кэш восстанавливается из GitHub Actions cache, а не из диска прошлого runner. Cargo incremental build переиспользует только совместимые результаты; затронутые crates могут пересобираться.
- Не путать длительность всего workflow с чистым временем компиляции. При анализе времени отдельно измерять setup/toolchain, fmt/Clippy/tests, Cargo build и artifact upload.
- Сохранять немедленную загрузку EXE после компиляции и не повторять build для smoke, если можно использовать artifact того же commit.
- Перед любым изменением CI читать [docs/RELEASE_PIPELINE_POLICY.md](docs/RELEASE_PIPELINE_POLICY.md) и актуальный workflow.


## Обязательное разделение build artifact и QA — 2026-12-24

Собранные EXE должны быть загружены немедленно отдельным artifact с именем `ACE-Windows-x64-Binaries-QA-PENDING-<SHA>` и файлом `BUILD-STATUS.txt`. Маркировка обязана говорить: build успешен, полный QA ещё не завершён, это не официальный проверенный релиз. Только после upload запускаются fmt, Clippy и Rust tests; они должны исполняться независимо (`if: always()`, `continue-on-error: true`) и не могут отменять/удалять уже загруженные EXE. PE audit, GUI screenshot и installer smoke запускаются независимо от Clippy/tests при наличии успешного build/Setup prerequisites. Portable ZIP и официальный portable release разрешены только после успешных обязательных проверок portable: fmt, Clippy, Rust tests, Windows build и PE audit. Setup включать в официальный релиз только после успешных Setup build и installer/Explorer smoke. При QA failure EXE artifact остаётся доступен, но никогда не обозначается как QA-passed. Следовать [docs/RELEASE_PIPELINE_POLICY.md](docs/RELEASE_PIPELINE_POLICY.md).


Дополнение к политике CI: `continue-on-error` на независимых QA steps не должен маскировать итоговый статус. В конце workflow выполнить обязательный итоговый gate: при провале build/fmt/Clippy/tests/PE audit завершить run с failure после всех независимых этапов и публикации доступного QA-pending EXE artifact. RELEASE-QA.txt должен включать фактический outcome upload step.


## Standalone EXE publication rule

After mandatory portable QA passes, the canonical Windows package workflow must attach `ace-gui.exe` and `ace.exe` as separate versioned assets to the official GitHub Release, alongside the portable ZIP, and include both in SHA256SUMS.txt. Never call QA-pending artifacts official release assets. Update README.md, CURRENT_STATE.md, RELEASES.md and docs/RELEASE_PIPELINE_POLICY.md with workflow changes.


## Автоматическое обновление README при каждом GitHub Release

- Каждый опубликованный GitHub Release обязан автоматически обновлять управляемый блок `<!-- BEGIN AUTO-RELEASE -->` … `<!-- END AUTO-RELEASE -->` в README.md ветки `main`.
- Для этого используется отдельный workflow `.github/workflows/release-readme.yml`, реагирующий на `release.published` и `release.edited`. Он получает фактические данные Release через GitHub API: tag/version, publication date, release URL и полный список реально прикреплённых assets с прямыми download URLs.
- Workflow заменяет только содержимое управляемого блока, сохраняет остальной README, коммитит изменение непосредственно в `main` через `GITHUB_TOKEN` с `contents: write` и затем повторно читает README для проверки.
- Если маркеры отсутствуют/дублируются, README недоступен, API update не прошёл или проверка после записи не подтверждает tag и ссылки, workflow обязан завершиться failure. Нельзя молча пропускать обновление и объявлять задачу успешной.
- Не подменять отсутствие Release assets выдуманными ссылками: явно написать в блоке, что у релиза пока нет прикреплённых файлов.
- Не создавать ветки и PR. Коммит автоматизации через `GITHUB_TOKEN` не должен запускать повторную сборку; package workflow остаётся отдельным процессом.
- При изменении структуры блока или workflow обновлять этот раздел, README и `docs/RELEASE_PIPELINE_POLICY.md`.


### Важное дополнение: релизы, созданные самим GitHub Actions

GitHub не запускает downstream workflows на события, вызванные стандартным `GITHUB_TOKEN`. Поэтому автоматизация README обязана иметь два пути запуска: `release.published`/`release.edited` для ручной публикации/редактирования и `workflow_run.completed` успешного `Windows desktop package` для релизов, созданных CI. При `workflow_run` получать актуальный опубликованный релиз через GitHub API, а не ожидать вложенный release payload. Не считать одну только подписку на событие `release` достаточной.

- Дополнительно workflow сверяет блок README при каждом push в main и поддерживает ручной `workflow_dispatch`; эти пути самовосстановления используют latest published Release API. Автоматический коммит README помечается `[skip ci]`, чтобы не запускать повторную сборку.


## Обязательный контроль актуальности README (приоритет над старыми правилами)

- README — пользовательская витрина текущего продукта, а не только страница последнего релиза.
- После любого изменения `src/`, `tests/`, `Cargo.toml`, `Cargo.lock`, `build.rs`, `assets/`, `installer/`, `scripts/` или `.github/workflows/` README.md обязательно содержательно обновляется в том же commit.
- `.github/workflows/release-readme.yml` отвечает только за фактический блок последнего релиза и его assets. Он НЕ обновляет описание возможностей продукта.
- `.github/workflows/readme-freshness.yml` запускает fail-closed проверку README на каждом push в main. Скрипт `scripts/check_readme.py` сверяет версию с Cargo.toml, последний релиз и все реальные asset URLs с GitHub Release API, а также проверяет, что README изменён вместе с продуктовыми файлами.
- Если проверка красная, работа не завершена. Исполнитель обязан исправить README и повторно пройти gate; нельзя отключать проверку, ослаблять её или обходить через skip.
- Проверка механически подтверждает версию, релизные ссылки и факт обновления README в том же push. Смысловую точность описания новых функций обеспечивает исполнитель: он обязан изучить изменённый код и описать только реально реализованное, отделяя реализованное от проверенного и от ограничений.
- После существенного изменения проекта обновлять также CURRENT_STATE.md и соответствующие специализированные документы. CURRENT_STATE.md содержит только актуальную сводку; старые утверждения о pending/неопубликованном релизе должны быть явно историческими, а не выглядеть текущими.
