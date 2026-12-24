# ACE strategy planner prototype

Early portable C++17 strategy-planning library, not yet a file-copy application.

Build: cmake -S . -B build -DCMAKE_BUILD_TYPE=Release; cmake --build build -j; ctest --test-dir build --output-on-failure.

Tests exercise deterministic planner decisions only. They do not copy files or establish performance benefits. See ARCHITECTURE.md, TEST_PLAN.md and WINDOWS_SHELL_INTEGRATION.md.