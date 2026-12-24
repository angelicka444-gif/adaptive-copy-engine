# ACE project status
**As of:** 2026-12-11  
**Target:** Windows x64 desktop v1.0.0 by 2026-12-31. GUI + Explorer integration + installer are mandatory.  
**Status:** Rust foundation merged; product core and desktop features not yet implemented. Not release-ready.

## Merged and verified
- PR #19 merged to main as `a752ec7faa7514018a90aa2d0077bd615160c162`.
- Cargo crate, StrategyPlanner, Scanner and Rust CI are in main.
- Exact PR-head Rust CI run `48712559985` passed (Linux 18/18, Windows 17/17); Repository integrity `48712560058` passed.
- New push CI after merge was queued/in progress at the last check; verify before asserting post-merge green.

## Missing
Rust CopyJob, working CLI, GUI, Explorer context menus/clipboard, installer, release binary, tag and release.

## v1.0 critical path
1. Safe Rust CopyJob for file/tree with deterministic regression tests.
2. Russian desktop GUI: source/destination, queue/progress/cancel, conflicts/results, drag-drop.
3. Explorer static shell verbs: file/folder context action and background paste action; safe quoting and registration/unregistration.
4. Windows x64 Setup EXE, shortcuts, shell integration, clean uninstaller/upgrade.
5. Windows/Linux CI; exact Windows x64 package; setup + optional ZIP; release notes/checksums; GitHub Release/tag v1.0.0.

## Safety gates
No overwrite by default; bounded memory; safe temp lifecycle; no partial final files; immutable source; fail closed on symlink/reparse; handle-bound path safety; no false success. Do not claim Windows 10/11 runtime support beyond real evidence.
