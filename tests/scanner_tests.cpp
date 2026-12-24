#include "adaptive_copy/scanner.hpp"

#include <cstdlib>
#include <filesystem>
#include <fstream>
#include <iostream>
#include <limits>
#include <string>
#if defined(__unix__) || defined(__APPLE__)
#include <unistd.h>
#endif

using namespace adaptive_copy;
namespace fs = std::filesystem;
namespace {
int failures = 0;
void Check(bool condition, const std::string& name) {
    if (!condition) { ++failures; std::cerr << "FAIL: " << name << '\n'; }
    else std::cout << "PASS: " << name << '\n';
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

    ScanOptions no_diagnostics = thresholds;
    no_diagnostics.maximum_retained_issues = 0;
    const auto bounded_diagnostics = ScanWorkload(
        base / "does-not-exist", no_diagnostics);
    Check(!bounded_diagnostics.complete && bounded_diagnostics.issues.empty() &&
          bounded_diagnostics.dropped_issue_count == 1,
          "scanner can cap retained diagnostics without hiding incomplete status");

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
        std::cout << "SKIP: symlink cycle test unavailable: " << ec.message() << '\n';
    }

#if defined(__unix__) || defined(__APPLE__)
    if (::geteuid() == 0) {
        std::cout << "SKIP: permission-denied traversal test requires a non-root user.\n";
    } else {
        const auto denied = base / "denied";
        fs::create_directories(denied, ec);
        WriteFile(denied / "hidden.bin", 1);
        fs::permissions(denied, fs::perms::none, fs::perm_options::replace, ec);
        if (ec) {
            std::cout << "SKIP: cannot restrict test directory permissions: "
                      << ec.message() << '\n';
            ec.clear();
        } else {
            const auto denied_scan = ScanWorkload(base, thresholds);
            std::error_code restore_error;
            fs::permissions(denied, fs::perms::owner_all,
                            fs::perm_options::replace, restore_error);
            bool retained_increment_issue = false;
            for (const auto& issue : denied_scan.issues) {
                if (issue.operation == "iterate_directory" && issue.path == denied) {
                    retained_increment_issue = true;
                }
            }
            Check(!denied_scan.complete,
                  "permission-denied subtree marks scan incomplete");
            Check(retained_increment_issue,
                  "iterator increment error retains denied directory context");
            Check(!restore_error, "restore permissions after denied-directory test");
        }
    }
#endif

    fs::remove_all(base, ec);
    if (failures) return EXIT_FAILURE;
    std::cout << "All scanner tests passed.\n";
    return EXIT_SUCCESS;
}
