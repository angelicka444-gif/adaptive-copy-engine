# Build and test report — 2026-12-07

## Scope

Workload scanner module only. The validation harness was created in /mnt/data/ace-scanner and is not part of the repository. It compiled the scanner header/source and scanner tests against a local copy of the current StrategyPlanner header. This is not a clean build of the complete repository snapshot.

## Environment and commands

Linux x86_64 container; GCC 14.2.0, Clang 17.0.0, CMake 3.x.

GCC Release:
```sh
cmake -S . -B build -DCMAKE_BUILD_TYPE=Release
cmake --build build -j2
ctest --test-dir build --output-on-failure
```
Result: PASS, CTest 1/1, 12 assertions.

Clang Release:
```sh
cmake -S . -B build-clang -DCMAKE_BUILD_TYPE=Release -DCMAKE_CXX_COMPILER=clang++
cmake --build build-clang -j2
ctest --test-dir build-clang --output-on-failure
```
Result: PASS, CTest 1/1, 12 assertions.

GCC Debug with AddressSanitizer and UndefinedBehaviorSanitizer:
```sh
cmake -S . -B build-asan -DCMAKE_BUILD_TYPE=Debug \
  -DCMAKE_CXX_FLAGS='-fsanitize=address,undefined -fno-omit-frame-pointer' \
  -DCMAKE_EXE_LINKER_FLAGS='-fsanitize=address,undefined'
cmake --build build-asan -j2
ctest --test-dir build-asan --output-on-failure
```
Result: PASS, CTest 1/1, 12 assertions.

Final local harness build logs had no compiler warnings. Linux directory-symlink cycle test executed and passed.

## Coverage

- Recursive and non-recursive traversal.
- Regular-file count and exact byte aggregation.
- Inclusive small/large threshold boundaries.
- Invalid threshold ordering.
- Missing root error.
- uint64 total-byte overflow rejection without mutating the prior summary.
- Directory symlink cycle avoidance.

## Not tested

- Complete top-level repository CMake build against the exact GitHub HEAD.
- MSVC, Windows 10 22H2 or Windows 11.
- Win32 GetFileAttributesW / FILE_ATTRIBUTE_REPARSE_POINT branch, including junctions.
- ACL-denied directories, file disappearance races, concurrent tree mutation.
- Cancellation, progress, per-file manifest, physical HDD/SSD/NVMe/USB/network devices.
- Copy correctness, hashes, performance or Explorer integration.

The Windows reparse-point implementation is present but is not claimed as validated. This increment is not a release.


---

# Root project build verification — 2026-12-08

This section supersedes the earlier "complete top-level repository CMake build" item in the historical Not tested list above. The original standalone-harness results remain historical and are not rewritten.

## Exact repository CI evidence

- Repository HEAD after cross-platform fixes: `05dacd65ab76ae4ada238bb54e27efabb33241db`.
- Pull-request run #5: https://github.com/angelicka444-gif/adaptive-copy-engine/actions/runs/47905727879 — PASS.
- Main push run #7: https://github.com/angelicka444-gif/adaptive-copy-engine/actions/runs/47905966335 — PASS.
- Commands executed in each matrix job:

```sh
# Linux
cmake -S . -B build -DCMAKE_BUILD_TYPE=Release
cmake --build build --config Release --parallel 2
ctest --test-dir build -C Release --output-on-failure

# Windows / Visual Studio generator
cmake -S . -B build -A x64
cmake --build build --config Release --parallel 2
ctest --test-dir build -C Release --output-on-failure
```

## Toolchains and results

| Runner | Compiler | Configure | Build | CTest |
|---|---|---:|---:|---:|
| Ubuntu latest | GCC 15.2.0 | PASS | PASS | 2/2 PASS |
| Ubuntu latest | Clang 21.1.8 | PASS | PASS | 2/2 PASS |
| Windows latest | MSVC 19.52.37029.0 | PASS | PASS | 2/2 PASS |

CTest targets: `strategy_planner`, `workload_scanner`.

The first full root build exposed two compile blockers that were not caught by the earlier standalone harnesses:
1. GCC/Clang LP64 type mismatch in `std::min` after division of `uint64_t` by `16ULL`; fixed by using explicitly typed `std::uint64_t{16}` and `std::uint64_t{8}` divisors.
2. MSVC Windows SDK macro collision on the local identifier `small`; fixed by renaming it to `is_small`.

## Boundaries

- This verifies a clean root build and the two existing unit-test targets on GitHub-hosted runners.
- It does not verify runtime behavior on a user's Windows 10 22H2 or Windows 11 installation.
- It does not close scanner error/race QA: deterministic entry-status failure, disappearance between enumeration and stat, iterator increment failure, ACL-denied directories and concurrent tree mutation remain outstanding.
- Win32 reparse-point behavior is compiled by MSVC but not yet exercised by dedicated Windows runtime tests.
- No CopyJob, real file-copy behavior, cancellation, integrity hashing, performance benchmark or Explorer integration is covered.


## Scanner iterator error regression — 2026-12-08

- Scanner now fails closed on `recursive_directory_iterator::increment(ec)`: record the issue and break immediately rather than clearing the error and continuing.
- Added a POSIX permission-denied subtree regression test. On non-root POSIX runners it asserts that the scan is incomplete and the `iterate_directory` issue retains the denied directory path. Windows and root executions skip this specific permission test.
- CI PR run #14 and main run #15 passed on GCC 15.2.0, Clang 21.1.8 and MSVC 19.52.37029.0; 2/2 CTest on each.
- This does not close all scanner QA. Entry-status failure injection, file disappearance between enumeration and stat, concurrent mutation and Windows ACL/reparse-point runtime tests remain outstanding.
