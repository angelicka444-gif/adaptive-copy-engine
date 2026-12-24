#include "adaptive_copy/copy_job.hpp"
#include "adaptive_copy/scanner.hpp"
#include "adaptive_copy/strategy.hpp"

#include <algorithm>
#include <cstdint>
#include <filesystem>
#include <iostream>
#include <string>
#include <thread>

namespace {
const char* StatusName(adaptive_copy::CopyFileStatus status) noexcept {
    using adaptive_copy::CopyFileStatus;
    switch (status) {
    case CopyFileStatus::copied: return "COPIED";
    case CopyFileStatus::conflict: return "CONFLICT";
    case CopyFileStatus::skipped: return "SKIPPED";
    case CopyFileStatus::cancelled: return "CANCELLED";
    case CopyFileStatus::failed: return "FAILED";
    }
    return "UNKNOWN";
}

void PrintFileResult(const adaptive_copy::CopyFileResult& result, void*) noexcept {
    std::ostream& output = result.status == adaptive_copy::CopyFileStatus::copied
        ? std::cout : std::cerr;
    output << '[' << StatusName(result.status) << "] "
           << result.bytes_copied << " bytes: " << result.message << '\n';
}

void PrintIssue(const adaptive_copy::CopyJobIssue& issue, void*) noexcept {
    std::cerr << "[ISSUE] " << issue.operation << ": " << issue.message << '\n';
}

int Run(const std::filesystem::path& source,
        const std::filesystem::path& destination) {
    std::error_code ec;
    const auto source_status = std::filesystem::symlink_status(source, ec);
    if (ec) {
        std::cerr << "Cannot inspect source: " << ec.message() << '\n';
        return 1;
    }
    const bool source_is_file = std::filesystem::is_regular_file(source_status);
    const bool source_is_directory = std::filesystem::is_directory(source_status);
    if (!source_is_file && !source_is_directory) {
        std::cerr << "Source must be a regular file or a real directory.\n";
        return 1;
    }

    adaptive_copy::WorkloadSummary workload;
    if (source_is_file) {
        const auto size = std::filesystem::file_size(source, ec);
        if (ec) {
            std::cerr << "Cannot inspect source size: " << ec.message() << '\n';
            return 1;
        }
        workload.file_count = 1;
        workload.total_bytes = size;
        workload.small_file_count = size <= 1024ULL * 1024ULL ? 1 : 0;
        workload.large_file_count = size >= 128ULL * 1024ULL * 1024ULL ? 1 : 0;
    } else {
        adaptive_copy::ScanOptions scan_options;
        // The CLI needs only the aggregate workload and completeness flag.
        // Do not retain potentially thousands of path diagnostics in RAM.
        scan_options.maximum_retained_issues = 0;
        const auto scan = adaptive_copy::ScanWorkload(source, scan_options);
        if (scan.complete) {
            workload = scan.workload;
        } else {
            // The scan is advisory only. CopyDirectoryTree performs its own
            // fail-closed traversal and reports any errors encountered there.
            workload.file_count = 1;
            std::cerr << "Warning: workload scan was incomplete; using a conservative plan.\n";
        }
    }

    adaptive_copy::HostResources host;
    host.logical_processors = std::max(1U, std::thread::hardware_concurrency());
    adaptive_copy::DeviceEndpoint unknown_source;
    adaptive_copy::DeviceEndpoint unknown_destination;
    const auto plan = adaptive_copy::StrategyPlanner::Build(
        unknown_source, unknown_destination, workload, host);
    const auto buffer_bytes = std::clamp<std::uint64_t>(
        plan.buffer_bytes_per_io_slot, 64ULL * 1024ULL, 8ULL * 1024ULL * 1024ULL);

    if (source_is_file) {
        adaptive_copy::CopyFileOptions options;
        options.buffer_bytes = buffer_bytes;
        const auto result = adaptive_copy::CopyOneFile(source, destination, options);
        PrintFileResult(result, nullptr);
        if (result.status == adaptive_copy::CopyFileStatus::copied) {
            std::cout << "Strategy: " << adaptive_copy::ToString(plan.strategy)
                      << "; buffer: " << buffer_bytes << " bytes.\n";
            return 0;
        }
        if (result.status == adaptive_copy::CopyFileStatus::conflict) return 2;
        if (result.status == adaptive_copy::CopyFileStatus::cancelled) return 3;
        return 1;
    }

    adaptive_copy::CopyDirectoryOptions options;
    options.buffer_bytes = buffer_bytes;
    options.on_file_result = &PrintFileResult;
    options.on_issue = &PrintIssue;
    const auto result = adaptive_copy::CopyDirectoryTree(source, destination, options);
    std::cout << "Files: " << result.files_seen
              << "; copied: " << result.files_copied
              << "; conflicts: " << result.files_conflicted
              << "; skipped: " << result.files_skipped
              << "; failed: " << result.files_failed
              << "; cancelled: " << result.files_cancelled
              << "; bytes: " << result.bytes_copied << ".\n"
              << "Strategy: " << adaptive_copy::ToString(plan.strategy)
              << "; buffer: " << buffer_bytes << " bytes.\n";
    if (result.cancelled) return 3;
    if (result.files_conflicted != 0) return 2;
    if (result.files_failed != 0 || result.files_skipped != 0 ||
        result.issue_count != 0 || !result.traversal_complete) {
        return 1;
    }
    return 0;
}

void Usage() {
    std::cerr << "Usage: ace_cli copy <source-file-or-directory> <destination>\n";
}
}

#ifdef _WIN32
int wmain(int argc, wchar_t* argv[]) {
    if (argc != 4 || std::wstring(argv[1]) != L"copy") {
        Usage();
        return 64;
    }
    return Run(std::filesystem::path(argv[2]), std::filesystem::path(argv[3]));
}
#else
int main(int argc, char* argv[]) {
    if (argc != 4 || std::string(argv[1]) != "copy") {
        Usage();
        return 64;
    }
    return Run(std::filesystem::path(argv[2]), std::filesystem::path(argv[3]));
}
#endif
