#include "adaptive_copy/copy_job.hpp"

#include <atomic>
#include <cstdlib>
#include <filesystem>
#include <fstream>
#include <iostream>
#include <iterator>
#include <string>

namespace fs = std::filesystem;
using namespace adaptive_copy;
namespace {
int failures = 0;
void Check(bool value, const char* message) {
    if (!value) { std::cerr << "FAIL: " << message << '\n'; ++failures; }
}
void Write(const fs::path& path, const std::string& value) {
    std::ofstream out(path, std::ios::binary);
    out.write(value.data(), static_cast<std::streamsize>(value.size()));
}
std::string Read(const fs::path& path) {
    std::ifstream in(path, std::ios::binary);
    return {std::istreambuf_iterator<char>(in), std::istreambuf_iterator<char>()};
}
}
int main() {
    const auto root = fs::temp_directory_path() / "ace-copy-job-tests";
    std::error_code ec;
    fs::remove_all(root, ec);
    fs::create_directories(root / "out");
    const std::string payload(3 * 1024 * 1024 + 17, 'A');
    Write(root / "source.bin", payload);

    CopyFileOptions options;
    options.buffer_bytes = 64 * 1024;
    const auto copied = CopyOneFile(root / "source.bin", root / "out" / "copy.bin", options);
    Check(copied.status == CopyFileStatus::copied, "single file copied");
    Check(copied.bytes_copied == payload.size(), "reported byte count");
    Check(Read(root / "out" / "copy.bin") == payload, "destination bytes match source");

    const auto conflict = CopyOneFile(root / "source.bin", root / "out" / "copy.bin", options);
    Check(conflict.status == CopyFileStatus::conflict, "existing destination is not overwritten");
    Check(Read(root / "out" / "copy.bin") == payload, "conflict preserves destination");

    std::atomic_bool cancel{true};
    options.cancel = &cancel;
    const auto cancelled = CopyOneFile(root / "source.bin", root / "out" / "cancel.bin", options);
    Check(cancelled.status == CopyFileStatus::cancelled, "pre-cancelled copy reports cancellation");
    Check(!fs::exists(root / "out" / "cancel.bin"), "cancelled copy publishes no final file");
    bool temporary_left = false;
    for (const auto& entry : fs::directory_iterator(root / "out")) {
        if (entry.path().filename().string().find(".ace-tmp-") != std::string::npos) {
            temporary_left = true;
        }
    }
    Check(!temporary_left, "cancelled copy removes its active temporary file");

    options.cancel = nullptr;
    options.buffer_bytes = 0;
    const auto invalid = CopyOneFile(root / "source.bin", root / "out" / "invalid.bin", options);
    Check(invalid.status == CopyFileStatus::failed, "zero buffer rejected");

    fs::remove_all(root, ec);
    if (failures != 0) return EXIT_FAILURE;
    std::cout << "All CopyJob tests passed.\n";
    return EXIT_SUCCESS;
}
