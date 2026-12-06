# Build report — 2026-12-06

Independent re-check during import: Linux container, GCC 14.2.0, CMake Release. Command: cmake -S . -B build-gcc -DCMAKE_BUILD_TYPE=Release && cmake --build build-gcc -j2 && ctest --test-dir build-gcc --output-on-failure && ./build-gcc/ace_strategy_tests. Result: configure/build successful; CTest 1/1; direct assertions 15/15.

Clang 17 Release and GCC Debug AddressSanitizer+UndefinedBehaviorSanitizer were reported successful in the preceding session but were not rerun here. No Windows build, Explorer test, physical storage test or throughput benchmark. This is a strategy-planner prototype, not a file-copy application.