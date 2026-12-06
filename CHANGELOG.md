# Changelog

## 2026-12-06 — Initial strategy-planner source import
- Imported portable C++17 planner, tests and engineering documentation into the permanent ACE repository.
- Independently rechecked GCC 14.2.0 Release: build passed, CTest 1/1, direct assertions 15/15.
- Clarified that project licensing is not selected; no LICENSE file was added.
- No Windows build, actual file copy engine, Explorer extension or physical-device benchmark is included.

## 2026-12-06 — Strict buffer-budget cap regression fix
- Fixed the planner so `max_buffer_budget_bytes` remains a hard upper bound even when `min_buffer_per_io_bytes` is configured higher.
- Applied the same clamp to invalid-workload fallback.
- Added regression coverage; 16/16 assertions pass under GCC Release, Clang Release and GCC ASan+UBSan on Linux.
