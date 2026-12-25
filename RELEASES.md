# История релизов ACE

Официальных GitHub Releases пока нет.

## v1.0.0 — прежний временный пакет, не официальный релиз

- В декабре 2026 в ветку `temporary-release-files` публиковались файлы с именами `ACE-Setup-1.0.0.exe` и `ACE-Portable-1.0.0-win-x64.zip`.
- Они собраны со старого snapshot и не содержат обязательные исправления GUI/Explorer от 24 декабря.
- Git tag `v1.0.0` и полноценный GitHub Release не создавались.
- Считать эти бинарники устаревшими; не устанавливать как текущую версию.

## v1.0.1 — текущий release candidate

- Версия единожды задаётся в Cargo.toml.
- Планируемые assets: `ACE-Setup-1.0.1.exe`, `ACE-Portable-1.0.1-win-x64.zip`, `SHA256SUMS.txt`.
- Сначала обязательны Rust fmt/Clippy/tests, Windows x64 build, PE icon/subsystem/version audit, GUI smoke, NSIS install/uninstall, Explorer context menu, CF_HDROP folder paste, CLI version/cancellation checks.
- Статус: **QA pending; release не опубликован** до успешного завершения Actions и проверки assets.

## Правила выпуска

Для каждого фактического релиза фиксировать tag/SHA, дату, версии Windows реально проверенные, изменения, известные ограничения, команды сборки, test evidence и SHA-256 опубликованных файлов. Hosted Windows CI не является доказательством работы на реальном пользовательском Windows 10/11 устройстве.

Подробные правила единого источника SemVer: [VERSIONING.md](VERSIONING.md).


## Обязательное разделение portable и installer QA

Portable binary artifact загружается сразу после Windows Rust build. Installer smoke-test не блокирует сохранение или публикацию portable ZIP. При успешном portable QA допускается portable-only release; Setup EXE включается в официальный релиз только после успешного installer smoke-test. При ошибке smoke Setup остаётся только диагностическим artifact и не объявляется проверенным. См. [docs/RELEASE_PIPELINE_POLICY.md](docs/RELEASE_PIPELINE_POLICY.md).


## CI: единый workflow и кэширование сборки

Windows release pipeline поддерживает один канонический workflow `.github/workflows/desktop-package.yml`. Повторные сборки используют этот же workflow; дублирующие workflow-файлы не создаются. Cargo registry, git dependencies и `target/` кэшируются через `Swatinem/rust-cache@v2` с общим Windows/MSVC ключом. Hosted runner остаётся временным, поэтому cache restore не гарантирует отсутствие полной пересборки. При каждом релизе время setup, проверок, собственно Cargo build и artifact upload должно оцениваться раздельно.


## Обязательные правила доставки — обновлено 2026-12-24

- Два EXE загружаются сразу после сборки отдельным артефактом с маркировкой **QA PENDING** и BUILD-STATUS.txt. Это не официальный релиз.
- Clippy и Rust tests выполняются после upload и независимо друг от друга; их ошибка не удаляет EXE artifact.
- PE audit и GUI screenshot запускаются независимо от Clippy/tests; installer smoke — независимо от них при успешной сборке Setup.
- Portable ZIP и portable release публикуются только при успешных fmt, Clippy, Rust tests, Windows build и PE audit.
- Setup включается в официальный релиз только после успешного installer/Explorer smoke-test.
- Если quality gate падает, EXE остаются доступны как собранные, но не полностью QA-проверенные; официальный portable релиз не создаётся.


Итог Actions: независимые QA steps не прерываются при ошибках, однако финальный mandatory portable QA gate выставляет failure, если обязательные проверки не прошли. Upload outcome бинарного artifact включается в RELEASE-QA.txt.


## Standalone EXE assets — pipeline rule added 2026-12-25

For releases generated after this workflow change and passing mandatory portable QA, GitHub Release assets must include individual `ACE-GUI-<version>-win-x64.exe` and `ACE-CLI-<version>-win-x64.exe`, as well as portable ZIP and checksums. The existing v1.0.1 Release was verified to have portable ZIP, RELEASE-QA.txt and SHA256SUMS.txt but no standalone EXE files; attachment status for any subsequent run must be confirmed from the GitHub Release API.


## v1.0.1 — опубликованный GitHub Release (проверено 2026-12-25)

- Tag: [v1.0.1](https://github.com/angelicka444-gif/adaptive-copy-engine/releases/tag/v1.0.1).
- Release опубликован 2026-12-24; GitHub Release API подтверждает пять assets: GUI EXE, CLI EXE, portable ZIP, RELEASE-QA.txt и SHA256SUMS.txt.
- Отдельные GUI и CLI EXE доступны непосредственно на странице релиза.
- После каждого последующего `release.published`/`release.edited` workflow `.github/workflows/release-readme.yml` обязан обновлять блок последнего релиза в README и проверять записанное содержимое через GitHub API.


## Автоматическая синхронизация README

Для публикации через CI README обновляется по успешному `workflow_run` workflow `Windows desktop package`, поскольку событие `release.published` от стандартного `GITHUB_TOKEN` не запускает другие workflows. Для ручных публикаций/изменений остаются события `release.published` и `release.edited`. См. `AGENTS.md` и `docs/RELEASE_PIPELINE_POLICY.md`.
