# Временная публикация Windows-пакетов

Ветка `temporary-release-files` служит резервным способом получить бинарные файлы, если GitHub Release не создаётся.

## Текущая схема

Единая версия берётся из корневого `Cargo.toml`. После успешной Windows QA workflow публикует пакет в версионную папку:

`release/vX.Y.Z/`

Например для кандидата 1.0.1:
- `release/v1.0.1/ACE-Setup-1.0.1.exe`
- `release/v1.0.1/ACE-Portable-1.0.1-win-x64.zip`
- `release/v1.0.1/SHA256SUMS.txt`

Каждый релиз сохраняется отдельно; более старые каталоги не перезаписываются.

## Старый snapshot 1.0.0

В корневом каталоге `release/` могли остаться старые файлы версии 1.0.0 от старого workflow. Они не являются официальным релизом и не содержат исправлений от 24 декабря. Не распространять их как актуальные.

## Обычный GitHub Release

После того как PR с прошедшими проверками слит в main, Windows desktop workflow выполняет ту же полную QA-сборку и создаёт GitHub Release с тегом `vX.Y.Z`, установщиком, portable ZIP и SHA-256. Тег проверяется относительно Cargo.toml.


## Независимость от installer smoke-test

Бинарники `ace-gui.exe` и `ace.exe` должны загружаться отдельным artifact сразу после Windows build, до установки и Explorer smoke. Неудачный smoke не блокирует portable ZIP. Portable-only release разрешён после прохождения относящихся к нему обязательных проверок; Setup включается в релиз только при успешном installer smoke. Полные правила: [docs/RELEASE_PIPELINE_POLICY.md](docs/RELEASE_PIPELINE_POLICY.md).
