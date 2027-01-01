# История выпусков ACE

## v1.0.9

Опубликованный portable-релиз от 2026-12-30:  
https://github.com/angelicka444-gif/adaptive-copy-engine/releases/tag/v1.0.9

Assets:
- GUI: ACE-GUI-1.0.9-win-x64.exe
- CLI: ACE-CLI-1.0.9-win-x64.exe
- Portable ZIP: ACE-Portable-1.0.9-win-x64.zip
- RELEASE-QA.txt
- SHA256SUMS.txt

## Политика распространения

ACE распространяется **только в portable-формате**. Установщик, Setup EXE и инсталляционный сценарий не входят в продукт и не должны возвращаться в roadmap или CI. Пользователь самостоятельно распаковывает ZIP и запускает GUI EXE.

Explorer integration регистрируется приложением в HKCU и управляется из настроек ACE. Это не установщик: отдельная установка приложения не требуется.

QA-pending artifacts не считаются релизом. Для официального релиза обязательны успешные portable QA gates и проверка скачиваемых assets.
