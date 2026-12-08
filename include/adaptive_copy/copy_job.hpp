#pragma once

#include <atomic>
#include <cstdint>
#include <filesystem>
#include <string>

namespace adaptive_copy {

enum class CopyFileStatus { copied, conflict, cancelled, failed };

struct CopyFileOptions {
    std::uint64_t buffer_bytes{1024ULL * 1024ULL};
    const std::atomic_bool* cancel{nullptr};
};

struct CopyFileResult {
    CopyFileStatus status{CopyFileStatus::failed};
    std::filesystem::path source;
    std::filesystem::path destination;
    std::uint64_t bytes_copied{0};
    std::string message;
};

// Copies one regular file. The destination is never replaced. Data is written
// to an exclusively-created sibling temporary file and published by an
// atomic hard-link operation only after the complete write succeeds.
CopyFileResult CopyOneFile(const std::filesystem::path& source,
                           const std::filesystem::path& destination,
                           const CopyFileOptions& options = {});

} // namespace adaptive_copy
