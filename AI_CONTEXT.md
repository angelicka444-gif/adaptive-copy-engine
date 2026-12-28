# ACE — AI project context

Repository: github.com/angelicka444-gif/adaptive-copy-engine

## Current product
ACE is a Windows x64 desktop application written in stable Rust/Cargo. It has a Russian eframe/egui GUI, a separate CLI, file/tree CopyJob and Windows Explorer integration.

Distribution is portable-only:
- ace-gui.exe
- ace.exe
- ACE-Portable-<version>-win-x64.zip
- RELEASE-QA.txt and SHA256SUMS.txt

Users extract the archive to a folder they choose and launch the executable. Explorer integration is managed from ACE settings and writes only ACE-owned per-user registry entries.

## Engineering rules
- Rust/Cargo only for active product implementation; C++ is legacy reference.
- Preserve no-overwrite, bounded streaming, sibling temporary files, flush/sync, atomic publication, cancellation and source immutability.
- Fail closed on symlink/reparse paths. Do not claim TOCTOU resistance without implementation and tests.
- StrategyPlanner must affect the real copy path.
- File work must not block the GUI thread.
- Never overwrite or delete third-party registry data.
- No global hooks or process injection.

## Release rules
Canonical Windows workflow: .github/workflows/desktop-package.yml.
Required gates: fmt, Clippy -D warnings, Rust tests, Windows x64 build, PE audit, Explorer smoke and real GUI screenshot.
Official Release assets: standalone GUI EXE, standalone CLI EXE, portable ZIP, QA report and SHA-256 checksums. QA-pending artifacts are not official releases.

## Verification discipline
Always fetch latest main, current PR heads and Actions runs. Tie every claim to exact SHA, run URL and timestamp. Hosted CI does not prove runtime compatibility on physical Windows 10/11 devices.


## Hotkeys and Explorer details verified in source (2026-12-28)
- Custom hotkeys support Ctrl/Alt/Shift/Win plus a letter, digit or F1–F24; old single-key C/V settings migrate to Alt+C/Alt+V.
- Do not clear the clipboard to detect Explorer selection. Use clipboard sequence change and verify Explorer is still foreground.
- Temporarily unregister the relevant RegisterHotKey IDs while synthesizing or forwarding shortcuts to avoid recursion.
- Background paste command auto-starts CopyJob. QA must execute a real copy and compare file/tree contents.
- Registry ownership requires exact quoted executable + exact arguments, with ACE owner and portable executable path markers. Delete only exact known ACE values.
- GUI owns and joins the file worker; on drop signal cancellation then join; recover from channel disconnect.
