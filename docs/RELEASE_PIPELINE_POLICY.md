# Политика быстрой и отказоустойчивой публикации Windows-пакетов ACE

Эта политика обязательна для всех агентов, разработчиков и CI workflows. Цель — сохранить собранные EXE независимо от результатов последующего QA, не выдавая непроверенный бинарник за официальный релиз.

## 1. Немедленная выдача EXE с честной маркировкой

- Сразу после успешного `cargo build --release --bins --target x86_64-pc-windows-msvc` следующим GitHub Actions step загрузить `ace-gui.exe` и `ace.exe отдельным artifact.
- Artifact называется `ACE-Windows-x64-Binaries-QA-PENDING-<commit-sha>` и содержит `BUILD-STATUS.txt`: build успешен, полный QA на момент загрузки ещё не завершён, артефакт не является официальным релизом.
- Загрузка не зависит от Clippy, Rust tests, PE audit, GUI screenshot, NSIS, Explorer integration или installer smoke.
- Срок хранения — не менее 30 дней. Факт доступности подтверждать только после успешного upload step.

## 2. Независимые проверки после загрузки

- После загрузки EXE запускать форматирование, Clippy и Rust tests отдельными steps с `if: always()` и `continue-on-error: true`. Ошибка одного не отменяет запуск остальных и не удаляет бинарный artifact.
- PE audit, GUI screenshot и installer/Explorer smoke также запускать независимо от Clippy/tests и друг от друга, насколько позволяют их собственные prerequisites. Для них использовать явные step IDs и ограниченные timeout там, где есть ожидание внешнего процесса.
- PE audit и screenshot требуют успешной сборки EXE; installer smoke требует успешной сборки Setup. Это зависимости по входным данным, а не зависимость от результатов Clippy/tests.
- Итоги всех проверок обязательно сохранять отдельно в QA report/artifact и логах workflow.

## 3. Условия portable и official release

- Отдельный EXE artifact сохраняется даже при ошибке Clippy, тестов, PE audit, screenshot или installer smoke. Он остаётся **собранным, но не полностью QA-проверенным**.
- Portable ZIP разрешено формировать и публиковать только при успешных обязательных проверках portable-пакета: форматирование, Clippy, Rust tests, Windows build и PE audit обоих бинарников. GUI screenshot и installer smoke не являются обязательными проверками portable ZIP.
- Если любой mandatory portable check завершился failure/skipped/cancelled, portable ZIP и официальный GitHub Release не публиковать. Уже загруженный EXE artifact оставить доступным с маркировкой QA pending.
- Setup EXE включать в официальный GitHub Release только если Setup build и полный installer/Explorer smoke-test завершились успешно. При провале/пропуске smoke Setup не включать в Release; если он собран, сохранить его как диагностический artifact.
- Не называть отдельный EXE artifact «релизом», «проверенной сборкой» или «прошедшим QA».

## 4. Требования к workflow

- Канонический workflow: `.github/workflows/desktop-package.yml`; не создавать дублирующие workflow.
- Порядок: checkout/toolchain/cache/version → Windows build → немедленный upload двух EXE + BUILD-STATUS → независимые fmt/Clippy/tests → независимые PE audit и GUI screenshot → NSIS/Setup → installer smoke → условная подготовка portable/release assets.
- Все QA steps после build должны использовать `if: always()` с явной проверкой необходимых входных step outcomes. Не полагаться на default skip-after-failure.
- Clippy/tests/PE audit/screenshot/smoke могут завершиться ошибкой без потери бинарного artifact. Их outcome должен остаться видимым.
- Portable preparation gate обязан проверять каждый mandatory portable check. Setup включать только при `setup_build == success` и `installer_smoke == success`.
- RELEASE-QA.txt обязан отражать реальные outcomes для build, upload, fmt, Clippy, tests, PE audit, screenshot, Setup build и smoke.

## 5. Отчёт и документация

После изменения workflow обновить этот документ, `AGENTS.md`, `README.md`, `RELEASES.md` и `CURRENT_STATE.md` в одном commit. В отчёте отдельно указывать commit SHA, workflow run, факт build, upload, outcomes QA, portable publication и GitHub Release. Не заявлять результат до проверки GitHub Actions и artifact/release API.

## 6. Скорость и кэш

- Использовать `Swatinem/rust-cache@v2` с устойчивым Windows/MSVC shared key и cache-target.
- Hosted runner эфемерен; кэш не гарантирует, что toolchain setup или полная пересборка исчезнут.
- Не повторять Cargo build ради smoke, если доступен artifact того же SHA.
- Время runner/toolchain, quality checks, build и artifact upload анализировать раздельно.


- Финальный step `Enforce mandatory portable QA result` обязан завершаться ошибкой, если build/fmt/Clippy/tests/PE audit не прошли. Это сохраняет честный красный итог Actions при `continue-on-error`, не прерывая независимые проверки и не удаляя EXE artifact.
- RELEASE-QA.txt фиксирует и результат непосредственной загрузки бинарного artifact.


## 7. Standalone EXE assets in the official Release

- When mandatory portable QA passes, copy `ace-gui.exe` and `ace.exe` from that exact Windows build into `release-assets/` as versioned standalone files (`ACE-GUI-<version>-win-x64.exe` and `ACE-CLI-<version>-win-x64.exe`).
- Include both individual EXE files in the official GitHub Release alongside the portable ZIP. Include them in `SHA256SUMS.txt`.
- These are the same binaries used inside the portable ZIP and share its exact commit/version. Do not upload QA-pending binaries as official Release assets.
- Update the workflow, README, AGENTS, CURRENT_STATE and RELEASES together whenever this delivery rule changes.


## 8. Автоматическая синхронизация README после публикации Release

README на главной странице репозитория должен показывать фактическую информацию о последнем опубликованном GitHub Release, а не вручную поддерживаемые или устаревшие сведения.

- Отдельный workflow `.github/workflows/release-readme.yml` запускается на событиях `release.published` и `release.edited`.
- Источник истины — объект Release из GitHub API, а не Cargo.toml, локальные переменные или заранее прописанные ссылки. Использовать фактические `tag_name`, `published_at`, `html_url`, `assets[].name` и `assets[].browser_download_url`.
- Workflow обновляет только блок README между `<!-- BEGIN AUTO-RELEASE -->` и `<!-- END AUTO-RELEASE -->`: название/версию, дату, страницу релиза, ссылки на каждый реально прикреплённый файл и ссылки на SHA256SUMS/RELEASE-QA, если они присутствуют.
- При отсутствии assets явно сообщить об этом в README; никогда не генерировать фиктивные ссылки.
- Запись выполняется непосредственно в `main` через GitHub Contents API и `GITHUB_TOKEN` с `contents: write`. Новые ветки и PR запрещены. После записи workflow повторно получает README и проверяет, что tag и ссылки совпадают с Release API.
- Отсутствие маркеров, ошибка чтения/записи, конфликт или неуспешная проверка должны давать видимый failed workflow. Нельзя считать обновление выполненным только потому, что событие Release поступило.
- Обновление README выполняется отдельным workflow после публикации Release, поэтому README не входит в tag commit самого релиза; tag остаётся привязан к исходному commit продукта. GitHub не запускает новые workflows от push, выполненного с `GITHUB_TOKEN`, что предотвращает цикл повторных сборок.
- При изменении автоматизации синхронно обновлять README, AGENTS.md, RELEASES.md, CURRENT_STATE.md и эту политику.


### Дополнение к разделу 8: release workflow использует GITHUB_TOKEN

Публикация через `softprops/action-gh-release` с `GITHUB_TOKEN` не гарантирует запуск отдельного workflow на событии `release.published`, поскольку GitHub подавляет downstream workflow events, инициированные этим токеном. Поэтому `.github/workflows/release-readme.yml` дополнительно слушает `workflow_run.completed` канонического `Windows desktop package`. Только успешный package run вызывает синхронизацию; при failure/cancelled README не обновляется. При этом прямые `release.published` и `release.edited` остаются для ручных публикаций и изменений.


Дополнительно updater проверяет актуальность блока при push в main и допускает ручной `workflow_dispatch`. Его собственный commit README содержит `[skip ci]`, чтобы не запускать packaging workflow повторно.


## 9. README freshness gate — обязательная проверка каждого изменения

Раздел «Последний релиз» и описание продукта — разные источники данных и разные обязанности.

- `.github/workflows/release-readme.yml` обновляет только AUTO-RELEASE по фактическому GitHub Release API. Его успешный запуск не означает, что весь README актуален.
- `.github/workflows/readme-freshness.yml` запускается на каждом push в main и проверяет README.
- `scripts/check_readme.py` сверяет версию README с `Cargo.toml`, сверяет последний опубликованный tag/URL/каждый asset URL с GitHub Release API и требует изменения README в том же push, если менялись исходники, тесты, сборка, ресурсы, установщик, скрипты или workflows.
- Любая ошибка означает failed check. Нельзя считать изменение завершённым до зелёного README freshness gate.
- Автоматический скрипт намеренно не пытается сочинять описание новых функций: автор изменения обязан изучить код и обновить описание вручную в том же commit. Утверждать только реализованные функции; отдельно указывать, что прошло QA, а что лишь присутствует в исходниках.
- При изменении продуктовых возможностей обновлять README и CURRENT_STATE.md вместе с соответствующими специализированными документами.
- README version block и release block имеют маркеры AUTO-PRODUCT и AUTO-RELEASE. AUTO-RELEASE обслуживает release updater; AUTO-PRODUCT содержит краткое описание продукта и актуальную версию, которую freshness gate сверяет с Cargo.toml.
