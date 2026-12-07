#include "adaptive_copy/scanner.hpp"

#include <cstdlib>
#include <filesystem>
#include <fstream>
#include <iostream>
#include <limits>
#include <string>

using namespace adaptive_copy;
namespace fs = std::filesystem;
namespace {
int failures = 0;
void Check(bool condition, const std::string& name) {
    if (!condition) { ++failures; std::cerr << "FAIL: " << name << '\\n'; }
    else std::cout << "PASS: " << name << '\\n';
}
void WriteFile(const fs::path& path, std::uint64_t bytes) {
    std::ofstream out(path, std::ios::binary);
    for (std::uint64_t i = 0; i < bytes; ++i) out.put('x');
}
}
int main() {
    const auto base = fs::temp_directory_path() / "ace-scanner-tests";
    std::error_code ec;
    fs::remove_all(base, ec);
    fs::create_directories(base / "nested");
    WriteFile(base / "zero.bin", 0);
    WriteFile(base / "small.bin", 10);
    WriteFile(base / "boundary-small.bin", 1024);
    WriteFile(base / "large.bin", 2048);
    WriteFile(base / "nested" / "nested.bin", 4);

    ScanOptions thresholds;
    thresholds.small_file_threshold_bytes = 1024;
    thresholds.large_file_threshold_bytes = 2048;
    const auto scanned = ScanWorkload(base, thresholds);
    Check(scanned.complete, "ordinary tree scan complete");
    Check(scanned.workload.file_count == 5, "counts regular files recursively");
    Check(scanned.workload.total_bytes == 3086, "sums exact byte sizes");
    Check(scanned.workload.small_file_count == 4, "small threshold is inclusive");
    Check(scanned.workload.large_file_count == 1, "large threshold is inclusive");

    ScanOptions shallow = thresholds;
    shallow.recursive = false;
    const auto nonrecursive = ScanWorkload(base, shallow);
    Check(nonrecursive.workload.file_count == 4, "nonrecursive mode skips child directories");

    ScanOptions invalid_thresholds = thresholds;
    invalid_thresholds.small_file_threshold_bytes = invalid_thresholds.large_file_threshold_bytes;
    const auto invalid = ScanWorkload(base, invalid_thresholds);
    Check(!invalid.complete && !invalid.issues.empty(), "overlapping thresholds rejected");

    const auto missing = ScanWorkload(base / "does-not-exist", thresholds);
    Check(!missing.complete && !missing.issues.empty(), "missing root reported as issue");

    WorkloadAccumulator overflow(thresholds);
    Check(overflow.AddFile(std::numeric_limits<std::uint64_t>::max()), "maximum single file size accepted");
    Check(!overflow.AddFile(1) && overflow.Overflowed(), "total byte overflow rejected");
    Check(overflow.Summary().file_count == 1 &&
          overflow.Summary().total_bytes == std::numeric_limits<std::uint64_t>::max(),
          "overflow leaves prior summary unchanged");

    const auto link = base / "loop";
    fs::create_directory_symlink(base, link, ec);
    if (!ec) {
        const auto with_link = ScanWorkload(base, thresholds);
        Check(with_link.complete && with_link.workload.file_count == 5,
              "directory symlink cycle is not followed");
    } else {
        std::cout << "SKIP: symlink cycle test unavailable: " << ec.message() << '\\n';
    }

    fs::remove_all(base, ec);
    if (failures) return EXIT_FAILURE;
    std::cout << "All scanner tests passed.\\n";
    return EXIT_SUCCESS;
}
