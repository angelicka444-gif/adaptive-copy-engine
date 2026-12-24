#include "adaptive_copy/scanner.hpp"

#include <limits>
#ifdef _WIN32
#ifndef NOMINMAX
#define NOMINMAX
#endif
#include <windows.h>
#endif

namespace adaptive_copy {
namespace {
void AddIssue(ScanResult& result, const ScanOptions& options,
              const std::filesystem::path& path, const char* operation,
              const std::error_code& error) {
    result.complete = false;
    if (result.issues.size() < options.maximum_retained_issues) {
        result.issues.push_back({path, operation, error});
    } else if (result.dropped_issue_count !=
               std::numeric_limits<std::uint64_t>::max()) {
        ++result.dropped_issue_count;
    }
}

[[maybe_unused]] bool IsReparsePoint(const std::filesystem::path& path,
                    const std::filesystem::file_status& status,
                    std::error_code& error) {
#ifdef _WIN32
    (void)status;
    const DWORD attributes = ::GetFileAttributesW(path.c_str());
    if (attributes == INVALID_FILE_ATTRIBUTES) {
        error = std::error_code(static_cast<int>(::GetLastError()),
                                std::system_category());
        return false;
    }
    return (attributes & FILE_ATTRIBUTE_REPARSE_POINT) != 0;
#else
    (void)path;
    error.clear();
    return std::filesystem::is_symlink(status);
#endif
}
}

WorkloadAccumulator::WorkloadAccumulator(ScanOptions options) noexcept
    : options_(options) {}

bool WorkloadAccumulator::AddFile(std::uint64_t size_bytes) noexcept {
    if (overflowed_) return false;
    constexpr auto max = std::numeric_limits<std::uint64_t>::max();
    if (summary_.file_count == max || summary_.total_bytes > max - size_bytes) {
        overflowed_ = true;
        return false;
    }
    const bool is_small = size_bytes <= options_.small_file_threshold_bytes;
    const bool large = size_bytes >= options_.large_file_threshold_bytes;
    if ((is_small && summary_.small_file_count == max) ||
        (large && summary_.large_file_count == max)) {
        overflowed_ = true;
        return false;
    }
    ++summary_.file_count;
    summary_.total_bytes += size_bytes;
    if (is_small) ++summary_.small_file_count;
    if (large) ++summary_.large_file_count;
    return true;
}

ScanResult ScanWorkload(const std::filesystem::path& root,
                        const ScanOptions& options) {
    ScanResult result;
    if (options.small_file_threshold_bytes >= options.large_file_threshold_bytes) {
        AddIssue(result, options, root, "validate_thresholds",
                 std::make_error_code(std::errc::invalid_argument));
        return result;
    }
    WorkloadAccumulator accumulator(options);
    std::error_code ec;
    const auto root_status = std::filesystem::symlink_status(root, ec);
    if (ec) {
        AddIssue(result, options, root, "symlink_status", ec);
        return result;
    }
    std::error_code reparse_error;
    if (IsReparsePoint(root, root_status, reparse_error)) {
        AddIssue(result, options, root, "root_is_reparse_point",
                 std::make_error_code(std::errc::operation_not_permitted));
        return result;
    }
    if (reparse_error) {
        AddIssue(result, options, root, "query_reparse_attributes", reparse_error);
        return result;
    }

    auto add_file = [&](const std::filesystem::path& path) {
        std::error_code size_error;
        const auto size = std::filesystem::file_size(path, size_error);
        if (size_error) {
            AddIssue(result, options, path, "file_size", size_error);
            return;
        }
        if (!accumulator.AddFile(size)) {
            result.arithmetic_overflow = accumulator.Overflowed();
            AddIssue(result, options, path, "accumulate",
                     std::make_error_code(std::errc::value_too_large));
        }
    };

    if (std::filesystem::is_regular_file(root_status)) {
        add_file(root);
        result.workload = accumulator.Summary();
        result.arithmetic_overflow = accumulator.Overflowed();
        return result;
    }
    if (!std::filesystem::is_directory(root_status)) {
        AddIssue(result, options, root, "validate_root",
                 std::make_error_code(std::errc::invalid_argument));
        return result;
    }

    std::filesystem::recursive_directory_iterator it(root,
        std::filesystem::directory_options::none, ec), end;
    if (ec) {
        AddIssue(result, options, root, "open_directory", ec);
        return result;
    }

    while (it != end) {
        const auto path = it->path();
        std::error_code status_error;
        const auto status = it->symlink_status(status_error);
        if (status_error) {
            AddIssue(result, options, path, "symlink_status", status_error);
        } else if (IsReparsePoint(path, status, reparse_error)) {
            // Windows: skip every FILE_ATTRIBUTE_REPARSE_POINT, including junctions.
            // Other platforms: skip symbolic links.
            it.disable_recursion_pending();
        } else if (reparse_error) {
            AddIssue(result, options, path, "query_reparse_attributes", reparse_error);
        } else if (std::filesystem::is_directory(status) && !options.recursive) {
            it.disable_recursion_pending();
        } else if (std::filesystem::is_regular_file(status)) {
            add_file(path);
        }
        it.increment(ec);
        if (ec) {
            AddIssue(result, options, path, "iterate_directory", ec);
            // Do not dereference or increment an iterator after an advancement
            // error. The scan is incomplete and must fail closed.
            break;
        }
    }
    result.workload = accumulator.Summary();
    result.arithmetic_overflow = accumulator.Overflowed();
    return result;
}

} // namespace adaptive_copy
