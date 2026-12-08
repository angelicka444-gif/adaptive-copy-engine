#pragma once

#include <atomic>
#include <cstdint>
#include <filesystem>
#include <string>

namespace adaptive_copy {

enum class CopyFileStatus { copied, conflict, skipped, cancelled, failed };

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

struct CopyJobIssue {
    std::filesystem::path path;
    std::string operation;
    std::string message;
};

// Callbacks are invoked synchronously on the copying thread. They must not
// throw and must not retain references to the supplied result/issue objects.
using CopyFileResultCallback = void (*)(const CopyFileResult&, void*) noexcept;
using CopyJobIssueCallback = void (*)(const CopyJobIssue&, void*) noexcept;

struct CopyDirectoryOptions {
    std::uint64_t buffer_bytes{1024ULL * 1024ULL};
    const std::atomic_bool* cancel{nullptr};
    // Maximum number of directory levels below the source root.
    std::uint32_t maximum_depth{256};
    // Streaming callbacks keep report memory bounded regardless of file count.
    CopyFileResultCallback on_file_result{nullptr};
    CopyJobIssueCallback on_issue{nullptr};
    void* callback_context{nullptr};
};

struct CopyDirectoryResult {
    std::uint64_t files_seen{0};
    std::uint64_t files_copied{0};
    std::uint64_t files_conflicted{0};
    std::uint64_t files_skipped{0};
    std::uint64_t files_cancelled{0};
    std::uint64_t files_failed{0};
    std::uint64_t bytes_copied{0};
    std::uint64_t issue_count{0};
    // False means traversal stopped early or a directory-level error prevented
    // part of the tree from being visited. File failures are counted separately.
    bool traversal_complete{true};
    bool cancelled{false};
};

// Copies the contents of source_directory into destination_directory, creating
// missing directories and merging into an existing destination directory.
// Existing files are never overwritten. Symlinks and Windows reparse points
// are skipped, not traversed. File outcomes and directory issues are streamed
// to callbacks so the engine does not retain an unbounded per-file manifest.
CopyDirectoryResult CopyDirectoryTree(
    const std::filesystem::path& source_directory,
    const std::filesystem::path& destination_directory,
    const CopyDirectoryOptions& options = {});

} // namespace adaptive_copy
