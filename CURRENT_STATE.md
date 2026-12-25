# Текущее состояние ACE

> **Актуальный статус на 2026-12-24 15:45 +05:00.** Эта запись имеет приоритет над более старыми датами и утверждениями ниже.
>
> - Default branch: `main`; актуальный HEAD: `8ec17cc4e1c5bd6b7dd1ec2dcbb132c3aa7d8e53`.
> - PR #22 закрыт как merged; его реализация находится в `main`. Старые утверждения ниже о том, что PR #22 открыт или CopyJob отсутствует в main, устарели.
> - Cargo package version: `1.0.1`; GitHub Release ещё не опубликован.
> - Последний Windows desktop package run на предыдущем HEAD `b9f4c924c8692cf6f67d2cc5c821b746be4885ca`: **cancelled**, не success. Он выполнил fmt, Clippy, tests, Windows build, PE audit, реальный GUI screenshot, Setup EXE; был отменён во время smoke-test installer/Explorer. Скриншот artifact `ACE-GUI-Screenshot` загружен в [run 51545862854](https://github.com/angelicka444-gif/adaptive-copy-engine/actions/runs/51545862854).
> - После push commit `8ec17cc4e1c5bd6b7dd1ec2dcbb132c3aa7d8e53` нужно проверить новые exact-HEAD runs. Предыдущий package run `51567626845` относится к родительскому SHA `0a2bc05d444d2f4e4cfdf9c425832e1f153743da` и не валидирует этот HEAD.
> - Scanner теперь ограничен глубиной 256 и fail-closed отклоняет symlink/Windows reparse points. Это не заменяет capability-bound traversal в CopyJob; scanner остаётся только предварительной оценкой workload.
>
> ---

**Последняя актуализация:** 2026-12-11  
**Дата проверки:** 2026-12-11  
**Дата фиксации текущего release candidate:** 2026-12-24  
**Цель:** ACE v1.0.1 — Windows x64 desktop с GUI, Explorer integration и installer до 2026-12-31.  
**Default branch:** main  
**Последний подтверждённый main commit на момент проверки:** 005f864b0096186960c7027ac578c07d992f70e5  
**Текущая версия Cargo.toml:** 1.0.1 (release candidate). **GitHub Release:** ещё нет.

## Уже в main
PR #19 (`feat(rust): land verified Rust Planner and Scanner foundation`) слит 2026-12-11:
- Cargo crate `adaptive-copy-engine`, stable Rust, без внешних dependencies.
- `src/lib.rs`, `src/strategy.rs`, `src/scanner.rs`.
- Rust StrategyPlanner, Scanner и Rust CI.
- PR head `591a9d85c3769b0db27f97d6f8facaae752d3cc5`; Rust CI run `48712559985` PASS (Linux 18/18, Windows 17/17); Repository integrity `48712560058` PASS.
- Merge commit: `a752ec7faa7514018a90aa2d0077bd615160c162`.
- Post-merge runs at time of record: Rust CI `48848070442` queued; Repository integrity `48848070357` in progress. Не считать их PASS до завершения.

## Работа в PR #22 — CopyJob, GUI и исполнение плана

PR #22 открыт, изменения ещё не находятся в main. В ветке `work/v1.0-copy-core` добавлены:
- Rust CopyJob с capability-based открытием файлов/каталогов, ограниченным потоком записи, атомарной публикацией без перезаписи, отменой и отказом от symlink/reparse traversal.
- `parallel_copy`: предварительный обход выбранных файлов и деревьев каталогов, точная сводка количества/размера файлов, вызов `StrategyPlanner`, bounded sync queue, реальные worker threads и ограничение буфера каждого потока долей общего бюджета.
- GUI использует единый batch executor для выбранных файлов и папок; выводит фактическое количество worker threads и параметры плана, а также результаты по каждому файлу.
- Добавлены тесты parallel tree copy, сохранения пустых папок, конфликтов без перезаписи, отказа от symlink и предварительной отмены.
- Физическая топология носителей пока не определяется: endpoints передаются как `Unknown`. Планировщик поэтому выбирает консервативную стратегию, кроме распознанной нагрузки из множества маленьких файлов. Ускорение не заявляется без измерений.
- Проверки GitHub Actions для итогового HEAD должны быть завершены до объявления реализации проверенной. Не считать queued/in_progress run результатом PASS.

Остаётся вне PR #22: полноценная CLI-интеграция с batch executor, Explorer context menu/clipboard integration, installer, релизный бинарник и GitHub Release.

## Почему GitHub показывал 0% Rust
Rust-коммиты существовали на remote branch `rust/strategy-planner-foundation`, однако PR #19 оставался Draft и не был влит. Статистика языков и последняя активность главной страницы опирались на default branch main, где Rust-файлов не было. PR #19 теперь merged; Rust файлы есть в main. Не путать remote branch commits с merged default branch.

## Следующий critical path
1. Rust CopyJob: safe file + recursive directory copy, bounded streaming, no-overwrite, sibling temp, TOCTOU/reparse, cancellation and deterministic tests.
2. Russian GUI: source/destination, queue, start/cancel, progress, per-file results/errors/conflicts, drag/drop.
3. Explorer: context menu for files/folders and folder-background paste; documented shell integration; no hooks/injection.
4. Installer: Windows x64 per-user Setup EXE, shortcuts, shell registration, clean uninstall and upgrade.
5. Exact CI, Windows x64 release build, Setup EXE + optional ZIP, README/release notes/checksums, tag/Release v1.0.0.

## Known limitations
- Scanner currently uses standard path traversal and `FileType::is_symlink()`; Windows junction/other reparse, handle-bound traversal, race resistance and bounded depth are not proven.
- No Rust CopyJob yet. Do not ship legacy C++ as product implementation.
- Hosted Windows CI does not prove real Windows 10 22H2 or Windows 11 Explorer runtime behavior.
- License not selected; do not invent one. Installer signing certificate not confirmed; do not claim signed installer.


## Исправления Windows GUI/Explorer — 2026-12-24

Владелец подтвердил пять обязательных дефектов; критерии закреплены в `OWNER_ACCEPTANCE_2026-12-24.md`. Изменения опубликованы в PR #22, ветка `work/v1.0-copy-core`.

- REQ-017: Windows ICO добавлен в `assets/ace.ico`; `build.rs` встраивает его как PE resource через `winresource`; NSIS использует тот же файл для Setup/Uninstaller. В workflow добавлен шаг проверки RT_GROUP_ICON.
- REQ-018: `build.rs` передаёт `/SUBSYSTEM:WINDOWS` только бинарнику `ace-gui`; CLI `ace` остаётся console subsystem.
- REQ-019: executor публикует в UI фактический CopyPlan сразу после обхода дерева; интерфейс показывает стратегию, классификацию нагрузки, объём/число файлов, сведения о RAM/CPU и объяснение. Неизвестная физическая топология прямо отображается как неизвестная.
- REQ-020: executor публикует живые счётчики активных worker threads и ожидающих задач, число запланированных workers, ёмкость очереди и реальный размер буфера на поток.
- REQ-021: в настройках GUI добавлены статус, кнопки установки/удаления Explorer integration в HKCU; запуск reg.exe выполняется без окна консоли. Регистрация помечается ACE.Owner; чужие записи предварительно обнаруживаются и не перезаписываются. NSIS пишет маркер владения и при удалении проверяет его.

### Важное ограничение статуса

Эти исходные изменения записаны в GitHub, но по прямому указанию владельца после этого прохода сборки, тесты и runtime-проверки не выполнялись/не ожидались. Поэтому пункты отмечаются как **внесено в код, не проверено**, а не как подтверждённо работоспособные. Новый установщик/portable пакет для этих коммитов не публиковался; предыдущие бинарники не содержат этих исправлений. PR #22 остаётся открытым, main не обновлён.


Последнее изменение кода после фиксации документации: `2fa56b9f53f3ee4474be99327dfc41d45b6b407b` — повторная установка Explorer integration после её удаления разрешает повторно использовать оставленные пустые ключи реестра.


### Упаковка без проверок по распоряжению владельца

Последний code/workflow commit: `3c391a27e6b5d7b66b951cfc6bc1e687c150b9e6`. Windows package workflow настроен только на сборку binaries + NSIS Setup + portable ZIP + SHA-256 и запись артефактов в `temporary-release-files`. Форматирование, Clippy, unit tests, проверки PE icon, GUI screenshot, installer smoke и Explorer tests удалены из этого packaging workflow. Результат — непроверенный пакет. Выполнение и публикация артефактов не подтверждены; обычный GitHub Release/tag не создавался.


## QA и SemVer — актуально на 2026-12-24

- PR #22 branch HEAD с восстановленной QA-цепочкой: `aa282b41bc6caa2b179776b42abaa7d634d1f1fa`.
- Cargo.toml задаёт версию `1.0.1`; правила и соответствие установщика, PE metadata, CLI, GUI, ZIP и тега описаны в `VERSIONING.md`.
- Windows workflow возвращает fmt, Clippy, unit tests, PE icon/subsystem/version audit, GUI screenshot, NSIS install/uninstall, Explorer registry lifecycle, Shell COM verbs, CF_HDROP file-backed probes, CLI Ctrl+Break и упаковку.
- До успешного окончания Actions и проверки release assets статус 1.0.1 остаётся **QA pending**, не опубликован.
- Реальный Windows 10/11 пользовательский компьютер не доступен через hosted runner; это ограничение нужно сохранить даже при зелёном CI.
- Ранее временно опубликованные 1.0.0 binaries относятся к старому snapshot, не содержат декабрьские исправления и не считаются официальным релизом.



## Новая работа — REQ-022…025 (2026-12-24)
Владелец утвердил два независимых переключателя: Ctrl+C/Ctrl+V для ACE (по умолчанию выключено) и пользовательские горячие клавиши (по умолчанию включены: Alt+C/Alt+V), с возможностью переназначения. Требуется сохранение настроек, явная диагностика конфликтов и штатный RegisterHotKey/UnregisterHotKey без hooks/injection. До завершения exact-head QA считать реализацию pending.


## REQ-022…025 — глобальные горячие клавиши (реализация внесена, QA pending)

В коммите `6084264a79ef23c018c04ed4405c448246f8d28e` добавлен Windows-модуль глобальных сочетаний:
- Независимый переключатель перехвата Ctrl+C/Ctrl+V; начальное значение выключено.
- Независимый переключатель пользовательских сочетаний; начальное значение включено, значения Alt+C и Alt+V.
- Пользователь может назначить для копирования и вставки одну латинскую букву или цифру после Alt.
- Настройки сохраняются в `%APPDATA%\\ACE\\settings.ini` и загружаются при следующем запуске.
- Регистрация выполняется через RegisterHotKey; снятие — через UnregisterHotKey. При занятом/зарезервированном сочетании интерфейс показывает, что оно не зарегистрировано.
- Ctrl+C запрашивает выделение у активного Проводника штатной клавишной последовательностью и читает CF_HDROP; сочетание не запускает копирование, если активное окно не Проводник.
- Ctrl+V/Alt+V читает CF_HDROP, добавляет файлы в очередь и запускает существующий ACE batch executor в выбранную папку назначения.
- Новая логика не добавляет hooks, DLL injection или отдельную реализацию копирования.

Внесение кода не равно проверке. Для этого exact HEAD ожидаются fmt, Clippy, tests, Windows x64 build и package workflow; до их завершения считать функцию **реализованной, но не проверенной**. Hosted runner не заменяет runtime-проверку на Windows 10/11.


## Обязательное изменение процесса релиза — 2026-12-24

Владелец потребовал сделать выдачу собранных EXE независимой от длительных installer/Explorer smoke tests. С этого изменения все будущие агенты и workflows обязаны следовать `docs/RELEASE_PIPELINE_POLICY.md`:
- загружать `ace-gui.exe` и `ace.exe` отдельным artifact сразу после Windows build;
- не блокировать portable ZIP из-за installer smoke;
- включать Setup в официальный релиз только после успешного installer smoke;
- при провале smoke публиковать portable-only пакет при прохождении его обязательных проверок и сохранять Setup как диагностический artifact;
- фиксировать отдельно build, artifact upload, smoke outcome и GitHub Release.
Документальное правило внесено до изменения workflow. Реальное применение workflow ещё требует отдельного CI commit и проверки Actions run.


## Release pipeline implementation — 2026-12-24

Документальная политика применена в `.github/workflows/desktop-package.yml`:
- отдельная загрузка двух Windows EXE непосредственно после Cargo build;
- installer build и smoke-test не блокируют portable delivery;
- smoke-test имеет timeout, id и continue-on-error;
- Setup включается в официальный релиз только при успешном installer smoke;
- portable ZIP/checksums и RELEASE-QA.txt формируются при успешных fmt, Clippy, tests, Windows build и PE audit.

Статус проверки: workflow изменён в репозитории; выполнение нового Actions run и фактическая публикация пакета должны быть подтверждены отдельным run после этого commit.


## Единый Windows workflow и кэш Cargo — 2026-12-24

Владелец потребовал исключить создание новых workflow-файлов для каждого запуска и ускорить повторные сборки. Зафиксировано:
- Канонический workflow — `.github/workflows/desktop-package.yml`; повторные сборки идут через его обычные триггеры или `workflow_dispatch`.
- В workflow добавлен `Swatinem/rust-cache@v2` с `shared-key: windows-msvc` и кэшированием Cargo registry, git dependencies и `target/`.
- Политика внесена в `AGENTS.md`, `README.md`, `RELEASES.md` и `docs/RELEASE_PIPELINE_POLICY.md`.
- GitHub-hosted runner всё равно создаётся заново; cache action восстанавливает сохранённые данные. Это ускоряет повторные сборки, но не гарантирует инкрементальную компиляцию при любых изменениях.
- Фактическое ускорение и cache hit/miss должны быть подтверждены новым Actions run; до его завершения нельзя заявлять, что кэш уже дал выигрыш во времени.


## Исправление независимой выдачи EXE и QA — 2026-12-24

В workflow `.github/workflows/desktop-package.yml` внесено следующее изменение (commit фиксируется в следующей записи после публикации):
- Сразу после успешного Cargo Windows build отдельным artifact загружаются `ace-gui.exe`, `ace.exe` и `BUILD-STATUS.txt`; имя содержит `QA-PENDING` и SHA коммита.
- Только после upload запускаются fmt, Clippy и Rust tests. Каждый gate запускается независимо; его failure не отменяет и не удаляет уже загруженный artifact.
- PE audit и GUI screenshot запускаются независимо от Clippy/tests; Setup build и installer smoke используют только собственные build prerequisites.
- Portable ZIP допускается только при успешных fmt, Clippy, Rust tests, Windows build и PE audit.
- Setup включается в официальный GitHub Release только при успешном installer/Explorer smoke-test.
- QA pending EXE нельзя называть официальным релизом или проверенной сборкой.

До завершения exact-commit Actions run статусы проверок и факт публикации portable/Setup остаются **pending**. Не считать сам commit доказательством успешной сборки.


Уточнение реализации pipeline: все обязательные portable gates продолжают выполняться независимо, а финальный step возвращает общий Actions run в failure при провале build/fmt/Clippy/tests/PE audit. Так ошибки не скрываются из статуса run и не отменяют уже загруженный QA-pending EXE artifact. RELEASE-QA.txt содержит фактический upload outcome.


## Standalone EXE delivery update — 2026-12-25

- Verified run #149 (`51646369311`) at commit `028b0944ecd1f7e83f8ca7f620b1fe7570965187`: Windows package workflow completed successfully; fmt, Clippy, tests, PE audit, GUI screenshot, Setup build, installer smoke and Release publishing all reported success.
- Official GitHub Release `v1.0.1` currently includes portable ZIP, SHA256SUMS.txt and RELEASE-QA.txt. It did not include standalone EXE assets at the time checked.
- Workflow enhancement is being applied on main so subsequent passing portable QA attaches versioned GUI and CLI EXEs individually and hashes them. Actual attachment requires the resulting Actions run to complete and release API verification.


## Актуализация 2026-12-25 — релиз и README automation

- Актуальный `main` на момент записи: `50025a57b7a486f03b3aa5755d1b3fbd1dfc691e`; Windows package run #150 (`51702865520`) завершился success.
- GitHub Release `v1.0.1` опубликован. Через Release API подтверждены отдельные assets GUI EXE, CLI EXE, portable ZIP, RELEASE-QA.txt и SHA256SUMS.txt.
- В README приведён в порядок раздел текущего состояния; блок последнего релиза выделен маркерами AUTO-RELEASE.
- Добавляется отдельный workflow `.github/workflows/release-readme.yml`: он синхронизирует README после публикации/редактирования Release, используя реальные метаданные и ссылки из GitHub API, записывает изменение в main и проверяет его повторным чтением.


## Дополнение к README automation — 2026-12-25

Учитывая ограничение GitHub: событие `release.published`, созданное workflow через стандартный `GITHUB_TOKEN`, не запускает downstream workflows. В `.github/workflows/release-readme.yml` добавлен резервный триггер `workflow_run.completed` успешного `Windows desktop package`. При нём updater запрашивает последний опубликованный Release через API и синхронизирует блок README. Неуспешный package run не меняет README. Прямые release events сохранены для ручной публикации и редактирования.
