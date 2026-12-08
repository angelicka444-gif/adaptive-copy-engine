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
    return _wopen(path.c_str(), _O_CREAT | _O_EXCL | _O_WRONLY | _O_BINARY,
                  _S_IREAD | _S_IWRITE);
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
}

CopyFileResult CopyOneFile(const std::filesystem::path& source,
                           const std::filesystem::path& destination,
                           const CopyFileOptions& options) {
    if (options.buffer_bytes == 0 || options.buffer_bytes > kMaximumBufferBytes) {
        return Failure(source, destination,
                       "Buffer size must be between 1 byte and 8 MiB.");
    }
    std::error_code ec;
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

} // namespace adaptive_copy
