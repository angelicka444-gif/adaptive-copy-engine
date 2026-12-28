# История выпусков ACE

## v1.0.2
Опубликованный GitHub Release от 2026-12-27. Содержит GUI EXE, CLI EXE, portable ZIP, QA report и SHA-256; Setup EXE в этой версии отсутствует:
https://github.com/angelicka444-gif/adaptive-copy-engine/releases/tag/v1.0.2

## v1.0.1
Опубликованный GitHub Release. Состав и ссылки на фактические assets находятся на странице релиза:
https://github.com/angelicka444-gif/adaptive-copy-engine/releases/tag/v1.0.1

## Текущая политика
Единственный способ поставки — portable Windows x64 GUI/CLI EXE и ZIP. Setup EXE/installer не создаётся и не публикуется. Каждый релиз содержит инструкции, RELEASE-QA.txt и SHA256SUMS.txt.

QA-pending artifacts не считаются релизом. Для официального релиза обязательны успешные Windows build, installer install/reinstall/uninstall smoke, Explorer smoke, GUI screenshot, Rust quality gates и проверка скачиваемых assets.


## v1.0.3 (подготовка)

- Цель: Windows x64 per-user Setup EXE, ярлыки, Explorer registration, uninstall cleanup и upgrade/reinstall.
- Публикация разрешена только после успешных Windows installer smoke tests и проверки Setup asset в GitHub Release.
