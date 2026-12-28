# Тестирование ACE

## Локальные Rust проверки
```powershell
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets
cargo build --release --bins
```

## Portable Windows acceptance
- Windows x64 GUI и CLI собираются из одного exact commit.
- PE audit проверяет GUI icon resource, GUI/CUI subsystem и version metadata.
- GUI запускается на hosted Windows runner; screenshot делается из реального окна приложения и загружается как отдельный artifact.
- Portable ZIP содержит GUI EXE, CLI EXE и актуальную документацию.
- SHA256SUMS.txt проверяется против фактических assets.
- QA report содержит exact commit и outcomes каждого gate.

## Explorer acceptance
- Контекстные команды файлов/каталогов и background paste проверяются отдельно.
- Проверяется quoting путей с пробелами и Unicode.
- Проверяется безопасное добавление/удаление только принадлежащих ACE HKCU entries; чужие registry data должны сохраняться.
- Нет global hooks или injection.

## CopyJob safety
Проверять no-overwrite race, temp lifecycle, partial writes, flush/publication, source mutation, symlink/reparse, TOCTOU, bounded memory, error handling, cancellation, Unicode, длинные пути, пустые каталоги и per-file outcomes.

Hosted Windows CI доказывает поведение только на runner. Он не подтверждает runtime совместимость физических Windows 10 22H2/Windows 11 устройств.


## Hotkeys and GUI worker lifecycle
- Unit tests cover defaults/migration, modifier parsing, invalid/duplicate combinations and canonical ordering.
- Windows-only test registers two unused global RegisterHotKey chords, drops runtime and verifies the IDs can be registered again.
- Verify opt-in Ctrl+C/Ctrl+V, duplicate/cross-action conflicts, release of held modifiers and fallback to ordinary app shortcuts when clipboard has no file list.
- Verify queue item removal while idle, cancellation and close-window worker join; unexpected worker channel disconnect must clear running state and show an error.

## Real Explorer background-paste execution
- Windows workflow invokes Shell COM file/folder verbs, publishes CF_HDROP and reads it through the ACE GUI binary.
- It runs the actual --probe-paste-here-execute path, which invokes the same app.start_copy() path as the Explorer background verb.
- Assert the target contains the selected file and nested file from the selected directory, then compare their contents.
- This is hosted Windows runner evidence; physical Windows 10/11 remain a separate check.
