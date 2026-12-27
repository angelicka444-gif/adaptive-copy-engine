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


## Per-user Setup acceptance
- Setup EXE is x64-only and installs under the current user's LocalAppData without elevation.
- Start Menu shortcut is created; optional desktop shortcut follows the selected task.
- Setup invokes ACE's ownership-aware Explorer registration command.
- Reinstall/upgrade to the same AppId and directory succeeds without duplicating or overwriting foreign registry entries.
- Uninstall removes only active ACE-owned shell commands and installed files/shortcuts.
- Verify Setup EXE is present in the official Release and its hash is listed in SHA256SUMS.txt.
