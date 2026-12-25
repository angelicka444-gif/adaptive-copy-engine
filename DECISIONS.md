# Решения проекта ACE

## D-012 — чистый Rust
Продуктовая реализация, тесты и developer tools используют stable Rust/Cargo. C++ остаётся временной legacy reference и не развивается.

## D-013 — desktop-продукт
ACE — Windows x64 приложение с русским GUI, CLI и интеграцией Windows Explorer. CLI-only не является целевым продуктом.

## D-014 — portable-only distribution
ACE распространяется только как portable-приложение: GUI EXE, CLI EXE и ZIP. Пользователь сам выбирает папку и запускает EXE.

## D-015 — Explorer integration
Интеграция с Windows Explorer использует документированные shell/registry механизмы и записи текущего пользователя. Регистрация и удаление принадлежащих ACE записей доступны в настройках приложения. Чужие ключи и данные не изменять.

## D-016 — безопасность копирования
No-overwrite по умолчанию; bounded streaming; эксклюзивный sibling temp; flush/sync; атомарная публикация; очистка только своего temp; отмена без удаления завершённых файлов; fail-closed symlink/reparse. Не заявлять TOCTOU-защиту без реализации и тестов.

## D-017 — выпуск
GitHub Release включает GUI EXE, CLI EXE, portable ZIP, QA report и SHA-256. QA-pending artifacts не являются официальным релизом.
