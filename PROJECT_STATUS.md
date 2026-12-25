# ACE project status

**As of:** 2026-12-25  
**Product:** Windows x64 desktop application; portable distribution only.  
**Status:** v1.0.1 GitHub Release exists; current source includes Rust GUI/CLI, CopyJob and Explorer integration. Not all acceptance criteria are runtime-verified.

## Confirmed delivery
- Published v1.0.1 contains GUI EXE, CLI EXE, portable ZIP, RELEASE-QA.txt and SHA256SUMS.txt.
- Distribution is portable only. No installation package or system setup is part of ACE.
- Explorer integration is managed by the application in the current user's profile.

## Current implementation
- Stable Rust/Cargo; GUI uses eframe/egui.
- CopyJob supports file and recursive directory operations; StrategyPlanner participates in the copy path.
- Preserve no-overwrite, bounded memory, temp lifecycle, cancellation and fail-closed path handling.

## Remaining verification
1. Exact-head Rust/Windows QA and real GUI screenshot.
2. Explorer context/clipboard behavior and safe per-user registry lifecycle.
3. Deterministic failure/cancellation/source-mutation tests and Windows reparse-point tests.
4. Real Windows 10/11 runtime validation; hosted CI alone is insufficient.
5. Portable ZIP, standalone GUI/CLI assets and checksums for each release.

## Safety
No overwrite by default; no partial final files; source immutable; only own temporary files cleaned up. Do not claim TOCTOU protection or OS support without implementation and test evidence.
