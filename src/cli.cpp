#include "adaptive_copy/copy_job.hpp"
#include "adaptive_copy/strategy.hpp"

#include <algorithm>
#include <cstdint>
#include <filesystem>
#include <iostream>
#include <string>
#include <thread>

namespace {
int Run(const std::filesystem::path& source,
        const std::filesystem::path& destination) {
    std::error_code ec;
    const auto size = std::filesystem::file_size(source, ec);
    if (ec) {
        std::cerr << "Cannot inspect source: " << ec.message() << '\n';
        return 1;
    }

    adaptive_copy::WorkloadSummary workload;
    workload.file_count = 1;
    workload.total_bytes = size;
    workload.small_file_count = size <= 1024ULL * 1024ULL ? 1 : 0;
    workload.large_file_count = size >= 128ULL * 1024ULL * 1024ULL ? 1 : 0;

    adaptive_copy::HostResources host;
    host.logical_processors = std::max(1U, std::thread::hardware_concurrency());
    adaptive_copy::DeviceEndpoint unknown_source;
    adaptive_copy::DeviceEndpoint unknown_destination;
    const auto plan = adaptive_copy::StrategyPlanner::Build(
        unknown_source, unknown_destination, workload, host);

    adaptive_copy::CopyFileOptions options;
    options.buffer_bytes = std::clamp<std::uint64_t>(
        plan.buffer_bytes_per_io_slot, 64ULL * 1024ULL, 8ULL * 1024ULL * 1024ULL);
    const auto result = adaptive_copy::CopyOneFile(source, destination, options);

    switch (result.status) {
    case adaptive_copy::CopyFileStatus::copied:
        std::cout << "Copied " << result.bytes_copied << " bytes.\n"
                  << "Strategy: " << adaptive_copy::ToString(plan.strategy)
                  << "; buffer: " << options.buffer_bytes << " bytes.\n";
        return 0;
    case adaptive_copy::CopyFileStatus::conflict:
        std::cerr << "Conflict: " << result.message << '\n';
        return 2;
    case adaptive_copy::CopyFileStatus::cancelled:
        std::cerr << "Cancelled: " << result.message << '\n';
        return 3;
    case adaptive_copy::CopyFileStatus::failed:
        std::cerr << "Copy failed: " << result.message << '\n';
        return 1;
    }
    return 1;
}

void Usage() {
    std::cerr << "Usage: ace_cli copy <source-file> <destination-file>\n";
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
