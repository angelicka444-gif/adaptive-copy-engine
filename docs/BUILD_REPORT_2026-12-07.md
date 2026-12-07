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
