# Rust migration

Продуктовая реализация ACE ведётся на stable Rust/Cargo. C++17/CMake — временная legacy reference, не развивать и удалить после завершения миграции.

Целевая архитектура:
- Rust CopyJob с bounded streaming, no-overwrite, sibling temp, atomic publication и cancellation.
- Русский desktop GUI на eframe/egui; файловые операции не блокируют UI.
- Отдельный CLI.
- Windows Explorer integration через документированные shell/registry механизмы, с per-user управлением из настроек ACE.
- Portable-only Windows x64 release: GUI EXE, CLI EXE, ZIP и SHA-256.
