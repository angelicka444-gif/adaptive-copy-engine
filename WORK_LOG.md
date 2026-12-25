# WORK LOG — ACE

## 2026-12-25 — Portable-only product decision

Владелец утвердил распространение ACE исключительно в portable-формате. Текущая поставка состоит из GUI/CLI EXE и portable ZIP. Сохранены SHA-256, GitHub Releases и управление Explorer integration из настроек самого приложения.

Текущая работа:
- удалить packaging scripts и workflow steps, относящиеся к созданию иных форматов поставки;
- убрать соответствующие файлы и устаревшие положения из активной документации;
- сохранить Explorer integration как отдельную функцию приложения;
- проверить README freshness, repository integrity, Rust CI и Windows package workflow на exact commit.

## Ранее опубликованные изменения

Проект переведён с C++/CMake на stable Rust/Cargo. Реализованы StrategyPlanner, scanner, CopyJob, GUI и CLI. Исторические решения и проверяемые состояния фиксируются в Git commit history.
