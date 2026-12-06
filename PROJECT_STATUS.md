# Project status

**Status:** early strategy-planner prototype; not release-ready. **Repository:** https://github.com/angelicka444-gif/adaptive-copy-engine. **Branch:** main. **Date:** 2026-12-06.

Verified: portable C++17 StrategyPlanner; deterministic tests. Linux GCC 14.2.0 Release configure/build passed, CTest 1/1, direct assertions 15/15. Earlier Clang 17 Release and GCC ASan+UBSan results are documented but were not rerun during import.

Not implemented: real file copying, scanner, device discovery, live adaptation, GUI, Explorer extension, installer, cancellation/resume, integrity verification. No Windows tests or physical device benchmarks.

Licensing: owner has not selected a project licence. No LICENSE file is added and no MIT claim is made. No FastCopy source was copied.

Next: implement scanner API and deterministic tests for overflow, inaccessible paths, reparse points and cycles; then specify CopyJob state machine before implementing writes.