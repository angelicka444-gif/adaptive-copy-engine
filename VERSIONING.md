# Версионирование ACE

Единственный источник SemVer — версия package в Cargo.toml. GitHub Actions проверяет соответствие тега версии Cargo и формирует имена portable assets.

## Формат Windows assets
- ACE-GUI-<version>-win-x64.exe
- ACE-CLI-<version>-win-x64.exe
- ACE-Portable-<version>-win-x64.zip
- RELEASE-QA.txt
- SHA256SUMS.txt

Все бинарные файлы и ZIP одного релиза должны происходить из одного exact commit/version. Workflow завершает работу ошибкой при несовпадении версии тега и Cargo.toml или при отсутствии обязательных файлов.
