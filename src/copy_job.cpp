#include "adaptive_copy/copy_job.hpp"

#include <array>
#include <chrono>
#include <cstdio>
#include <fstream>
#include <limits>
#include <new>
#include <system_error>
#include <thread>
#include <vector>

#ifdef _WIN32
#ifndef NOMINMAX
#define NOMINMAX
#endif
#include <windows.h>
#include <io.h>
#include <fcntl.h>
#include <sys/stat.h>
#include <share.h>
#else
#include <cerrno>
#include <fcntl.h>
#include <unistd.h>
#endif

namespace adaptive_copy {
namespace {
std::atomic_uint64_t temp_sequence{0};
constexpr std::uint64_t kMaximumBufferBytes = 8ULL * 1024ULL * 1024ULL;

int CreateExclusive(const std::filesystem::path& path) {
#ifdef _WIN32
    int descriptor = -1;
    const errno_t result = _wsopen_s(
        &descriptor, path.c_str(),
        _O_CREAT | _O_EXCL | _O_WRONLY | _O_BINARY,
        _SH_DENYNO, _S_IREAD | _S_IWRITE);
    return result == 0 ? descriptor : -1;
#else
    return ::open(path.c_str(), O_CREAT | O_EXCL | O_WRONLY, 0600);
#endif
}

std::filesystem::path MakeTempPath(const std::filesystem::path& destination) {
    const auto sequence = temp_sequence.fetch_add(1, std::memory_order_relaxed);
    const auto stamp = static_cast<std::uint64_t>(
        std::chrono::steady_clock::now().time_since_epoch().count());
    auto name = destination.filename().native();
#ifdef _WIN32
    name += L".ace-tmp-";
#else
    name += ".ace-tmp-";
#endif
    name += std::filesystem::path(std::to_string(stamp) + "-" +
                                  std::to_string(sequence)).native();
    return destination.parent_path() / name;
}

bool Cancelled(const CopyFileOptions& options) noexcept {
    return options.cancel != nullptr &&
           options.cancel->load(std::memory_order_relaxed);
}

void RemoveTemp(const std::filesystem::path& path) noexcept {
    std::error_code ignored;
    std::filesystem::remove(path, ignored);
}

CopyFileResult Failure(const std::filesystem::path& source,
                       const std::filesystem::path& destination,
                       const std::string& message,
                       CopyFileStatus status = CopyFileStatus::failed) {
    return {status, source, destination, 0, message};
}

bool IsReparsePoint(const std::filesystem::path& path,
                    const std::filesystem::file_status& status,
                    std::error_code& error,
                    bool* is_directory = nullptr) {
#ifdef _WIN32
    const DWORD attributes = ::GetFileAttributesW(path.c_str());
    if (attributes == INVALID_FILE_ATTRIBUTES) {
        if (std::filesystem::is_symlink(status)) {
            error.clear();
            return true;
        }
        error = std::error_code(static_cast<int>(::GetLastError()),
                                std::system_category());
        return false;
    }
    if (is_directory != nullptr) {
        *is_directory = (attributes & FILE_ATTRIBUTE_DIRECTORY) != 0;
    }
    error.clear();
    // std::filesystem::symlink_status is the authoritative symbolic-link
    // check; GetFileAttributes additionally catches junctions and other
    // Windows reparse-point types that are not reported as symlinks.
    return std::filesystem::is_symlink(status) ||
           (attributes & FILE_ATTRIBUTE_REPARSE_POINT) != 0;
#else
    (void)path;
    (void)is_directory;
    error.clear();
    return std::filesystem::is_symlink(status);
#endif
}

bool HasNoReparsePathComponents(const std::filesystem::path& path,
                                 std::error_code& error) {
    error.clear();
    const auto absolute = std::filesystem::absolute(path, error).lexically_normal();
    if (error) return false;

    auto current = absolute.root_path();
    for (const auto& component : absolute.relative_path()) {
        current /= component;
        const auto status = std::filesystem::symlink_status(current, error);
        if (error == std::errc::no_such_file_or_directory ||
            error == std::errc::not_a_directory) {
            error.clear();
            return true;
        }
        if (error) return false;
        if (!std::filesystem::exists(status)) return true;

        std::error_code reparse_error;
        if (IsReparsePoint(current, status, reparse_error)) {
            error = std::make_error_code(std::errc::operation_not_permitted);
            return false;
        }
        if (reparse_error) {
            error = reparse_error;
            return false;
        }
    }
    return true;
}

void AddJobIssue(CopyDirectoryResult& result,
                 const CopyDirectoryOptions& options,
                 const std::filesystem::path& path,
                 const char* operation,
                 const std::string& message) {
    ++result.issue_count;
    result.traversal_complete = false;
    if (options.on_issue != nullptr) {
        const CopyJobIssue issue{path, operation, message};
        options.on_issue(issue, options.callback_context);
    }
}

void ReportFile(CopyDirectoryResult& summary,
                const CopyDirectoryOptions& options,
                const CopyFileResult& file) {
    ++summary.files_seen;
    switch (file.status) {
    case CopyFileStatus::copied:
        ++summary.files_copied;
        if (summary.bytes_copied >
            std::numeric_limits<std::uint64_t>::max() - file.bytes_copied) {
            summary.bytes_copied = std::numeric_limits<std::uint64_t>::max();
            AddJobIssue(summary, options, file.destination, "sum_bytes",
                        "The aggregate copied-byte counter overflowed.");
        } else {
            summary.bytes_copied += file.bytes_copied;
        }
        break;
    case CopyFileStatus::conflict:
        ++summary.files_conflicted;
        break;
    case CopyFileStatus::skipped:
        ++summary.files_skipped;
        break;
    case CopyFileStatus::cancelled:
        ++summary.files_cancelled;
        break;
    case CopyFileStatus::failed:
        ++summary.files_failed;
        break;
    }
    if (options.on_file_result != nullptr) {
        options.on_file_result(file, options.callback_context);
    }
}

bool EnsureDestinationDirectory(const std::filesystem::path& path,
                                std::error_code& error) {
    error.clear();
    auto status = std::filesystem::symlink_status(path, error);
    if (error == std::errc::no_such_file_or_directory) {
        error.clear();
    } else if (error) {
        return false;
    } else if (std::filesystem::exists(status)) {
        bool is_directory = false;
        std::error_code reparse_error;
        if (IsReparsePoint(path, status, reparse_error, &is_directory)) {
            error = std::make_error_code(std::errc::operation_not_permitted);
            return false;
        }
        if (reparse_error) {
            error = reparse_error;
            return false;
        }
        if (!std::filesystem::is_directory(status)) {
            error = std::make_error_code(std::errc::not_a_directory);
            return false;
        }
        return true;
    }

    const bool created = std::filesystem::create_directory(path, error);
    if (error) return false;
    if (created) return true;

    // Another process may have created the directory between the status check
    // and create_directory. Reinspect it without accepting a link/reparse point.
    status = std::filesystem::symlink_status(path, error);
    if (error) return false;
    bool is_directory = false;
    std::error_code reparse_error;
    if (IsReparsePoint(path, status, reparse_error, &is_directory)) {
        error = std::make_error_code(std::errc::operation_not_permitted);
        return false;
    }
    if (reparse_error) {
        error = reparse_error;
        return false;
    }
    if (!std::filesystem::is_directory(status)) {
        error = std::make_error_code(std::errc::not_a_directory);
        return false;
    }
    return true;
}
}

CopyFileResult CopyOneFile(const std::filesystem::path& source,
                           const std::filesystem::path& destination,
                           const CopyFileOptions& options) {
    if (options.buffer_bytes == 0 || options.buffer_bytes > kMaximumBufferBytes) {
        return Failure(source, destination,
                       "Buffer size must be between 1 byte and 8 MiB.");
    }
    std::error_code ec;
    if (!HasNoReparsePathComponents(source, ec)) {
        return Failure(source, destination,
                       "Source path contains a symbolic link/reparse point or cannot be inspected: " +
                       ec.message());
    }
    const auto destination_parent = destination.parent_path().empty()
        ? std::filesystem::path(".") : destination.parent_path();
    if (!HasNoReparsePathComponents(destination_parent, ec)) {
        return Failure(source, destination,
                       "Destination parent contains a symbolic link/reparse point or cannot be inspected: " +
                       ec.message());
    }
    const auto source_status = std::filesystem::symlink_status(source, ec);
    if (ec) return Failure(source, destination, "Cannot inspect source: " + ec.message());
    if (std::filesystem::is_symlink(source_status) ||
        !std::filesystem::is_regular_file(source_status)) {
        return Failure(source, destination, "Source must be a regular non-symlink file.");
    }
    if (std::filesystem::exists(destination, ec)) {
        return Failure(source, destination, "Destination already exists.",
                       CopyFileStatus::conflict);
    }
    if (ec) return Failure(source, destination, "Cannot inspect destination: " + ec.message());
    const auto parent = destination.parent_path().empty()
        ? std::filesystem::path(".") : destination.parent_path();
    if (!std::filesystem::is_directory(parent, ec) || ec) {
        return Failure(source, destination, "Destination directory is unavailable.");
    }

    const auto initial_size = std::filesystem::file_size(source, ec);
    if (ec) return Failure(source, destination, "Cannot read source size: " + ec.message());
    const auto initial_time = std::filesystem::last_write_time(source, ec);
    if (ec) return Failure(source, destination, "Cannot read source timestamp: " + ec.message());

    std::vector<char> buffer;
    try {
        buffer.resize(static_cast<std::size_t>(options.buffer_bytes));
    } catch (const std::bad_alloc&) {
        return Failure(source, destination, "Insufficient memory for the bounded I/O buffer.");
    }

    std::ifstream input(source, std::ios::binary);
    if (!input) return Failure(source, destination, "Cannot open source for reading.");

    std::filesystem::path temporary;
    int fd = -1;
    for (unsigned attempt = 0; attempt < 32 && fd < 0; ++attempt) {
        temporary = MakeTempPath(destination);
        fd = CreateExclusive(temporary);
    }
    if (fd < 0) return Failure(source, destination, "Cannot create an exclusive temporary file.");

#ifdef _WIN32
    std::FILE* output = _wfdopen(fd, L"wb");
#else
    std::FILE* output = ::fdopen(fd, "wb");
#endif
    if (output == nullptr) {
#ifdef _WIN32
        _close(fd);
#else
        ::close(fd);
#endif
        RemoveTemp(temporary);
        return Failure(source, destination, "Cannot open temporary stream.");
    }

    std::uint64_t total = 0;
    bool ok = true;
    std::string error;
    while (true) {
        if (Cancelled(options)) {
            ok = false;
            error = "Copy cancelled.";
            break;
        }
        input.read(buffer.data(), static_cast<std::streamsize>(buffer.size()));
        const auto count = input.gcount();
        if (count > 0) {
            const auto written = std::fwrite(buffer.data(), 1,
                static_cast<std::size_t>(count), output);
            total += static_cast<std::uint64_t>(written);
            if (written != static_cast<std::size_t>(count)) {
                ok = false;
                error = "Write failed (possibly insufficient space or access denied).";
                break;
            }
        }
        if (input.eof()) break;
        if (!input) {
            ok = false;
            error = "Source read failed.";
            break;
        }
    }
    if (std::fflush(output) != 0) {
        ok = false;
        if (error.empty()) error = "Flushing temporary file failed.";
    }
#ifdef _WIN32
    if (_commit(_fileno(output)) != 0) {
#else
    if (::fsync(::fileno(output)) != 0) {
#endif
        ok = false;
        if (error.empty()) error = "Flushing file data to storage failed.";
    }
    if (std::fclose(output) != 0) {
        ok = false;
        if (error.empty()) error = "Closing temporary file failed.";
    }

    if (Cancelled(options)) {
        ok = false;
        error = "Copy cancelled.";
    }
    const auto final_size = std::filesystem::file_size(source, ec);
    if (ec || final_size != initial_size) {
        ok = false;
        if (error.empty()) error = "Source size changed during copy.";
    }
    const auto final_time = std::filesystem::last_write_time(source, ec);
    if (ec || final_time != initial_time) {
        ok = false;
        if (error.empty()) error = "Source timestamp changed during copy.";
    }
    if (total != initial_size) {
        ok = false;
        if (error.empty()) error = "Copied byte count differs from initial source size.";
    }
    if (!ok) {
        RemoveTemp(temporary);
        return Failure(source, destination, error,
                       error == "Copy cancelled." ? CopyFileStatus::cancelled
                                                  : CopyFileStatus::failed);
    }

    // Hard-link creation is atomic and fails if destination already exists.
    // It never replaces a destination the way some rename APIs can.
    std::filesystem::create_hard_link(temporary, destination, ec);
    if (ec) {
        RemoveTemp(temporary);
        const bool conflict = ec == std::errc::file_exists;
        return Failure(source, destination,
            conflict ? "Destination already exists."
                     : "Cannot publish completed file: " + ec.message(),
            conflict ? CopyFileStatus::conflict : CopyFileStatus::failed);
    }
    RemoveTemp(temporary);
    return {CopyFileStatus::copied, source, destination, total, "Copied."};
}

CopyDirectoryResult CopyDirectoryTree(
    const std::filesystem::path& source_directory,
    const std::filesystem::path& destination_directory,
    const CopyDirectoryOptions& options) {
    CopyDirectoryResult result;
    if (options.buffer_bytes == 0 || options.buffer_bytes > kMaximumBufferBytes) {
        AddJobIssue(result, options, source_directory, "validate_buffer",
                    "Buffer size must be between 1 byte and 8 MiB.");
        return result;
    }
    if (options.maximum_depth == 0) {
        AddJobIssue(result, options, source_directory, "validate_depth",
                    "Maximum directory depth must be greater than zero.");
        return result;
    }
    if (source_directory.empty() || destination_directory.empty()) {
        AddJobIssue(result, options, source_directory, "validate_paths",
                    "Source and destination paths must not be empty.");
        return result;
    }

    std::error_code ec;
    if (!HasNoReparsePathComponents(source_directory, ec)) {
        AddJobIssue(result, options, source_directory, "validate_source_path_components",
                    ec.message());
        return result;
    }
    const auto destination_parent = destination_directory.parent_path().empty()
        ? std::filesystem::path(".") : destination_directory.parent_path();
    if (!HasNoReparsePathComponents(destination_parent, ec)) {
        AddJobIssue(result, options, destination_parent,
                    "validate_destination_path_components", ec.message());
        return result;
    }
    const auto source_status = std::filesystem::symlink_status(source_directory, ec);
    if (ec) {
        AddJobIssue(result, options, source_directory, "inspect_source_root", ec.message());
        return result;
    }
    bool source_is_directory = false;
    std::error_code source_reparse_error;
    const bool source_is_reparse = IsReparsePoint(
        source_directory, source_status, source_reparse_error, &source_is_directory);
    if (source_reparse_error) {
        AddJobIssue(result, options, source_directory, "inspect_source_reparse_point",
                    source_reparse_error.message());
        return result;
    }
    if (source_is_reparse || !std::filesystem::is_directory(source_status)) {
        AddJobIssue(result, options, source_directory, "validate_source_root",
                    source_is_reparse ? "Source root is a symlink or reparse point."
                                      : "Source root must be a directory.");
        return result;
    }

    const auto canonical_source = std::filesystem::canonical(source_directory, ec);
    if (ec) {
        AddJobIssue(result, options, source_directory, "resolve_source_root", ec.message());
        return result;
    }
    const auto canonical_destination =
        std::filesystem::weakly_canonical(destination_directory, ec);
    if (ec) {
        AddJobIssue(result, options, destination_directory,
                    "resolve_destination_root", ec.message());
        return result;
    }
    const auto relative_destination =
        canonical_destination.lexically_relative(canonical_source);
    if (!relative_destination.empty() &&
        *relative_destination.begin() != std::filesystem::path("..")) {
        AddJobIssue(result, options, destination_directory,
                    "validate_destination_root",
                    "Destination must not be the source directory or a child of it.");
        return result;
    }

    auto destination_status = std::filesystem::symlink_status(destination_directory, ec);
    if (ec == std::errc::no_such_file_or_directory) {
        ec.clear();
    } else if (ec) {
        AddJobIssue(result, options, destination_directory,
                    "inspect_destination_root", ec.message());
        return result;
    } else if (std::filesystem::exists(destination_status)) {
        bool destination_is_directory = false;
        std::error_code destination_reparse_error;
        const bool destination_is_reparse = IsReparsePoint(
            destination_directory, destination_status,
            destination_reparse_error, &destination_is_directory);
        if (destination_reparse_error || destination_is_reparse ||
            !std::filesystem::is_directory(destination_status)) {
            AddJobIssue(result, options, destination_directory,
                        "validate_destination_root",
                        destination_reparse_error
                            ? destination_reparse_error.message()
                            : "Destination root must be a real directory, not a file or reparse point.");
            return result;
        }
    }

    const bool root_created = std::filesystem::create_directories(
        canonical_destination, ec);
    if (ec) {
        AddJobIssue(result, options, destination_directory,
                    "create_destination_root", ec.message());
        return result;
    }
    (void)root_created;

    std::filesystem::recursive_directory_iterator it(
        canonical_source, std::filesystem::directory_options::none, ec), end;
    if (ec) {
        AddJobIssue(result, options, canonical_source, "open_source_directory", ec.message());
        return result;
    }

    while (it != end) {
        if (options.cancel != nullptr &&
            options.cancel->load(std::memory_order_relaxed)) {
            result.cancelled = true;
            result.traversal_complete = false;
            break;
        }

        const auto source_path = it->path();
        const auto relative_path = source_path.lexically_relative(canonical_source);
        const auto destination_path = canonical_destination / relative_path;

        std::error_code status_error;
        const auto status = it->symlink_status(status_error);
        if (status_error) {
            it.disable_recursion_pending();
            AddJobIssue(result, options, source_path, "inspect_source_entry",
                        status_error.message());
        } else {
            bool entry_is_directory = false;
            std::error_code reparse_error;
            const bool is_reparse = IsReparsePoint(
                source_path, status, reparse_error, &entry_is_directory);
            if (reparse_error) {
                it.disable_recursion_pending();
                AddJobIssue(result, options, source_path,
                            "inspect_source_reparse_point", reparse_error.message());
            } else if (is_reparse) {
                it.disable_recursion_pending();
#ifdef _WIN32
                if (!entry_is_directory) {
                    ReportFile(result, options,
                        {CopyFileStatus::skipped, source_path, destination_path, 0,
                         "Skipped a Windows reparse-point file."});
                } else {
                    AddJobIssue(result, options, source_path,
                                "skip_reparse_directory",
                                "Skipped a Windows reparse-point directory.");
                }
#else
                ReportFile(result, options,
                    {CopyFileStatus::skipped, source_path, destination_path, 0,
                     "Skipped a symbolic link; link targets are never traversed."});
#endif
            } else if (std::filesystem::is_directory(status)) {
                const auto depth = static_cast<std::uint32_t>(it.depth());
                if (depth >= options.maximum_depth) {
                    it.disable_recursion_pending();
                    AddJobIssue(result, options, source_path, "maximum_depth",
                                "Maximum directory depth reached; this subtree was not copied.");
                } else {
                    std::error_code directory_error;
                    if (!EnsureDestinationDirectory(destination_path, directory_error)) {
                        it.disable_recursion_pending();
                        AddJobIssue(result, options, source_path,
                                    "create_destination_directory",
                                    directory_error.message());
                    }
                }
            } else if (std::filesystem::is_regular_file(status)) {
                CopyFileOptions file_options;
                file_options.buffer_bytes = options.buffer_bytes;
                file_options.cancel = options.cancel;
                const auto file_result = CopyOneFile(
                    source_path, destination_path, file_options);
                ReportFile(result, options, file_result);
                if (file_result.status == CopyFileStatus::cancelled) {
                    result.cancelled = true;
                    result.traversal_complete = false;
                    break;
                }
            } else {
                ReportFile(result, options,
                    {CopyFileStatus::skipped, source_path, destination_path, 0,
                     "Skipped a non-regular filesystem entry."});
            }
        }

        it.increment(ec);
        if (ec) {
            AddJobIssue(result, options, source_path,
                        "advance_source_iterator", ec.message());
            break;
        }
    }
    return result;
}

} // namespace adaptive_copy
