# ACE project status

**As of:** 2027-01-01  
**Product:** Windows x64 desktop application, Rust, portable distribution only.  
**Source version:** 1.0.9 (from Cargo.toml).  
**Latest published release:** [v1.0.9](https://github.com/angelicka444-gif/adaptive-copy-engine/releases/tag/v1.0.9).

## Distribution decision

- ACE is distributed only as a portable package: GUI EXE, CLI EXE, portable ZIP, release QA report and SHA-256 checksums.
- **There is no installer and no Setup EXE.** Do not add installer projects, setup workflows, uninstallers, install-time shortcuts or installer-specific upgrade logic.
- Users extract the ZIP to a folder of their choice and run `ace-gui.exe`.
- Explorer integration is registered per-user by the application itself and is removed through ACE settings. It must preserve registry values not owned by ACE.

## Product surface currently implemented

- Russian eframe/egui GUI with file and directory selection, drag-and-drop, queue management, start/cancel, progress and per-file outcomes.
- Copy operations execute outside the UI thread.
- CLI is provided as a separate `ace.exe`.
- Windows Explorer selected-item verbs and folder-background paste use the file-drop clipboard and the real CopyJob path.
- Configurable Alt+C / Alt+V hotkeys, optional Ctrl+C / Ctrl+V interception disabled by default, standard shortcut fallback, and no global keyboard hooks or process injection.
- StrategyPlanner selects bounded copy execution based on available topology and host resources; unknown topology uses conservative behavior.

## Required verification for each release commit

1. `cargo fmt --all -- --check`, Clippy with `-D warnings`, and `cargo test --all-targets`.
2. Windows x64 GUI and CLI release build, PE resource/subsystem audit, and real GUI screenshot.
3. Explorer shell/clipboard smoke test that performs actual file and nested-directory copies.
4. Portable ZIP, QA report and checksum generation only after mandatory gates pass.
5. Exact SHA, workflow conclusions, Release assets and downloadable URLs must be verified before calling a package ready.

## Known verification limits

- Hosted Windows CI is evidence for its runner, not proof of compatibility on every Windows 10/11 installation.
- No physical Windows 10 22H2 or Windows 11 user-machine test is claimed here.
- No performance gain is claimed without controlled hardware measurements.
- Do not claim TOCTOU protection or extended metadata preservation beyond the implementation and tests.
- Abrupt process termination or power loss can bypass Drop cleanup; stale temporary-file recovery is not implemented.
