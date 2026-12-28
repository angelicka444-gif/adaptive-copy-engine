# ACE project status

**As of:** 2026-12-28  
**Product:** Windows x64 desktop application; portable distribution only.  
**Source version:** 1.0.3.  
**Status:** GUI, configurable hotkeys and Explorer background paste are implemented in source. Exact-commit release QA is required before publication.

## Confirmed product scope
- Rust GUI (Russian) with source/destination, drag-and-drop, queue, per-item removal, start/cancel, progress and outcomes.
- Copy work runs on a worker thread. Closing the GUI requests cancellation and joins the worker; unexpected worker termination is surfaced instead of leaving the UI stuck.
- Global Alt+C / Alt+V defaults, editable modifier/key combinations, optional opt-in Ctrl+C/Ctrl+V, persistent per-user settings and conflict reporting.
- Standard shortcut fallback is forwarded when ACE has no usable file action; the clipboard is not emptied to detect Explorer selections.
- Explorer selected-item verbs and background folder paste. The real background-paste path starts CopyJob.
- Registry ownership is matched against the exact command and executable path. Portable relocation is handled through ACE-owned path metadata; foreign registry values are preserved.

## Required release QA
1. Rust fmt, Clippy with warnings denied, all-target tests and release build.
2. Windows x64 GUI/CLI build, PE icon/subsystem audit and actual GUI screenshot.
3. Shell COM invocation of selected-file and selected-folder verbs.
4. CF_HDROP read and real background paste copy of a file plus nested folder content.
5. Exact release commit, portable ZIP, checksums and all Release assets verified.

## Limits
- Hosted CI validates only its Windows runner. Physical Windows 10 22H2 and Windows 11 runtime compatibility remains unverified until tested on those systems.
- No performance/acceleration claim is made without controlled benchmarks.
- Do not claim TOCTOU protection or extended metadata preservation without matching tests.
