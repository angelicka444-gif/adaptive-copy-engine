#include "adaptive_copy/copy_job.hpp"

#include <atomic>
#include <cstdlib>
#include <filesystem>
#include <fstream>
#include <iostream>
#include <iterator>
#include <string>
#include <vector>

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
struct CaptureContext {
    std::vector<CopyFileResult> files;
    std::vector<CopyJobIssue> issues;
    std::atomic_bool* cancel_after_first{nullptr};
};
void CaptureFile(const CopyFileResult& result, void* opaque) noexcept {
    auto* context = static_cast<CaptureContext*>(opaque);
    context->files.push_back(result);
    if (context->cancel_after_first != nullptr && context->files.size() == 1) {
        context->cancel_after_first->store(true, std::memory_order_relaxed);
    }
}
void CaptureIssue(const CopyJobIssue& issue, void* opaque) noexcept {
    auto* context = static_cast<CaptureContext*>(opaque);
    context->issues.push_back(issue);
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

    const auto missing_source = CopyOneFile(
        root / "missing-source.bin", root / "out" / "missing-copy.bin", options);
    Check(missing_source.status == CopyFileStatus::failed,
          "missing source is reported as a failure");
    Check(!fs::exists(root / "out" / "missing-copy.bin"),
          "missing source publishes no destination");

    const auto missing_parent = CopyOneFile(
        root / "source.bin", root / "absent-parent" / "copy.bin", options);
    Check(missing_parent.status == CopyFileStatus::failed,
          "missing destination parent is reported as a failure");
    Check(!fs::exists(root / "absent-parent"),
          "single-file copy does not create missing destination parents");

    const auto directory_source = CopyOneFile(
        root, root / "out" / "directory-copy.bin", options);
    Check(directory_source.status == CopyFileStatus::failed,
          "directory source is rejected by CopyOneFile");

    const auto same_path = CopyOneFile(root / "source.bin", root / "source.bin", options);
    Check(same_path.status == CopyFileStatus::conflict,
          "copying a file onto itself is a no-overwrite conflict");
    Check(Read(root / "source.bin") == payload,
          "same-path conflict preserves source bytes");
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

    const auto tree_source = root / "tree-source";
    const auto tree_destination = root / "tree-destination";
    fs::create_directories(tree_source / "nested");
    fs::create_directories(tree_source / "empty");
    fs::create_directories(tree_destination);
    Write(tree_source / "conflict.bin", "source version");
    Write(tree_source / "nested" / "nested.bin", "nested payload");
    Write(tree_destination / "conflict.bin", "keep destination");
    Write(tree_destination / "destination-only.bin", "preserve destination-only data");
    CaptureContext tree_capture;
    CopyDirectoryOptions tree_options;
    tree_options.buffer_bytes = 64 * 1024;
    tree_options.on_file_result = &CaptureFile;
    tree_options.on_issue = &CaptureIssue;
    tree_options.callback_context = &tree_capture;
    const auto tree_result = CopyDirectoryTree(
        tree_source, tree_destination, tree_options);
    Check(tree_result.traversal_complete, "ordinary directory traversal completes");
    Check(tree_result.files_seen == 2, "tree reports every regular file");
    Check(tree_result.files_copied == 1 && tree_result.files_conflicted == 1,
          "tree reports copied and conflicting files separately");
    Check(tree_result.files_failed == 0 && tree_result.files_cancelled == 0,
          "tree has no unexpected file failures or cancellations");
    Check(Read(tree_destination / "conflict.bin") == "keep destination",
          "tree conflict does not overwrite existing bytes");
    Check(Read(tree_destination / "destination-only.bin") ==
              "preserve destination-only data",
          "tree merge preserves destination-only files");
    Check(Read(tree_destination / "nested" / "nested.bin") == "nested payload",
          "tree copies nested file bytes");
    Check(fs::is_directory(tree_destination / "empty"),
          "tree preserves empty directories");
    Check(tree_capture.files.size() == 2,
          "per-file outcomes are streamed through the callback");

    const auto empty_source = root / "empty-source";
    fs::create_directories(empty_source);
    const auto empty_result = CopyDirectoryTree(
        empty_source, root / "empty-destination");
    Check(empty_result.traversal_complete && empty_result.files_seen == 0 &&
          fs::is_directory(root / "empty-destination"),
          "empty source tree creates a valid empty destination");

    const auto nested_destination = tree_source / "inside-source";
    const auto rejected_nested = CopyDirectoryTree(tree_source, nested_destination);
    Check(!rejected_nested.traversal_complete && rejected_nested.issue_count != 0,
          "destination inside source is rejected to prevent self-copy recursion");
    Check(!fs::exists(nested_destination), "rejected nested destination is not created");

    const auto depth_source = root / "depth-source";
    fs::create_directories(depth_source / "one" / "two");
    Write(depth_source / "one" / "two" / "deep.bin", "deep");
    CopyDirectoryOptions shallow_options;
    shallow_options.maximum_depth = 1;
    const auto shallow_result = CopyDirectoryTree(
        depth_source, root / "depth-destination", shallow_options);
    Check(!shallow_result.traversal_complete && shallow_result.issue_count != 0,
          "maximum directory depth fails closed with an issue");
    Check(!fs::exists(root / "depth-destination" / "one" / "two" / "deep.bin"),
          "depth-limited subtree is not copied");

    const auto cancel_source = root / "cancel-source";
    fs::create_directories(cancel_source);
    Write(cancel_source / "first.bin", "first");
    Write(cancel_source / "second.bin", "second");
    std::atomic_bool cancel_tree{false};
    CaptureContext cancel_capture;
    cancel_capture.cancel_after_first = &cancel_tree;
    CopyDirectoryOptions cancel_options;
    cancel_options.cancel = &cancel_tree;
    cancel_options.on_file_result = &CaptureFile;
    cancel_options.callback_context = &cancel_capture;
    const auto cancel_result = CopyDirectoryTree(
        cancel_source, root / "cancel-destination", cancel_options);
    Check(cancel_result.cancelled && !cancel_result.traversal_complete,
          "tree cancellation stops traversal and marks an incomplete job");
    Check(cancel_result.files_copied == 1 && cancel_capture.files.size() == 1,
          "completed file is reported before tree cancellation");
    Check(fs::exists(cancel_capture.files.front().destination),
          "completed file remains published after tree cancellation");

    const auto symlink_source = root / "symlink-source";
    fs::create_directories(symlink_source / "real-directory");
    Write(symlink_source / "real.bin", "real");
    Write(symlink_source / "real-directory" / "inside.bin", "inside");
    std::error_code link_error;
    fs::create_symlink(symlink_source / "real.bin",
                       symlink_source / "linked.bin", link_error);
    if (!link_error) {
        const auto linked_file_copy = CopyOneFile(
            symlink_source / "linked.bin", root / "linked-file-copy.bin");
        Check(linked_file_copy.status == CopyFileStatus::failed,
              "CopyOneFile rejects a symbolic-link source");
        Check(!fs::exists(root / "linked-file-copy.bin"),
              "CopyOneFile does not publish bytes from a symbolic-link source");
        const auto symlink_destination = root / "symlink-destination";
        const auto symlink_result = CopyDirectoryTree(symlink_source, symlink_destination);
        Check(symlink_result.files_skipped == 1,
              "symbolic link is reported as a skipped entry");
        Check(!fs::exists(symlink_destination / "linked.bin"),
              "symbolic link target is not copied through the link");
    } else {
        std::cout << "SKIP: file symlink test unavailable: " << link_error.message() << '\n';
    }

    std::error_code directory_link_error;
    fs::create_directory_symlink(symlink_source / "real-directory",
                                 symlink_source / "linked-directory",
                                 directory_link_error);
    if (!directory_link_error) {
        const auto directory_link_destination = root / "directory-link-destination";
        const auto directory_link_result = CopyDirectoryTree(
            symlink_source, directory_link_destination);
#ifndef _WIN32
        Check(directory_link_result.files_skipped == 2,
              "file and directory symlinks are both reported as skipped entries");
#else
        Check(directory_link_result.issue_count != 0,
              "Windows directory reparse point is reported as an issue");
#endif
        Check(!fs::exists(directory_link_destination / "linked-directory" / "inside.bin"),
              "directory symlink target is never traversed");
    } else {
        std::cout << "SKIP: directory symlink test unavailable: "
                  << directory_link_error.message() << '\n';
    }

    std::error_code source_parent_link_error;
    fs::create_directory_symlink(root, root / "source-parent-link",
                                 source_parent_link_error);
    if (!source_parent_link_error) {
        const auto aliased_source_result = CopyDirectoryTree(
            root / "source-parent-link" / "tree-source",
            root / "source-parent-output");
        Check(!aliased_source_result.traversal_complete &&
              aliased_source_result.issue_count != 0,
              "source root reached through a symlink component is rejected");
        Check(!fs::exists(root / "source-parent-output"),
              "source ancestor symlink rejection creates no destination");
        const auto aliased_source_file = CopyOneFile(
            root / "source-parent-link" / "tree-source" / "nested" / "nested.bin",
            root / "source-parent-file-copy.bin");
        Check(aliased_source_file.status == CopyFileStatus::failed,
              "CopyOneFile rejects a source reached through a symlink component");
        Check(!fs::exists(root / "source-parent-file-copy.bin"),
              "source ancestor symlink is never used for file reads");
    } else {
        std::cout << "SKIP: source ancestor symlink test unavailable: "
                  << source_parent_link_error.message() << '\n';
    }

    std::error_code destination_parent_link_error;
    fs::create_directory_symlink(tree_destination,
                                 root / "destination-parent-link",
                                 destination_parent_link_error);
    if (!destination_parent_link_error) {
        const auto aliased_file_result = CopyOneFile(
            tree_source / "nested" / "nested.bin",
            root / "destination-parent-link" / "aliased.bin");
        Check(aliased_file_result.status == CopyFileStatus::failed,
              "CopyOneFile rejects a destination parent symlink");
        Check(!fs::exists(tree_destination / "aliased.bin"),
              "destination ancestor symlink is never used for publication");

        const auto aliased_tree_result = CopyDirectoryTree(
            tree_source, root / "destination-parent-link" / "tree-output");
        Check(!aliased_tree_result.traversal_complete &&
              aliased_tree_result.issue_count != 0,
              "CopyDirectoryTree rejects a destination parent symlink");
        Check(!fs::exists(tree_destination / "tree-output"),
              "destination ancestor symlink is never used for tree creation");
    } else {
        std::cout << "SKIP: destination ancestor symlink test unavailable: "
                  << destination_parent_link_error.message() << '\n';
    }

    std::error_code root_link_error;
    fs::create_directory_symlink(tree_source, root / "linked-source-root", root_link_error);
    if (!root_link_error) {
        const auto linked_root_result = CopyDirectoryTree(
            root / "linked-source-root", root / "linked-root-output");
        Check(!linked_root_result.traversal_complete &&
              linked_root_result.issue_count != 0,
              "a symlink used as the source root is rejected");
        Check(!fs::exists(root / "linked-root-output"),
              "rejected symlink source root creates no destination");
    } else {
        std::cout << "SKIP: source-root symlink test unavailable: "
                  << root_link_error.message() << '\n';
    }

    std::error_code destination_link_error;
    fs::create_directory_symlink(tree_destination,
                                 root / "linked-destination-root",
                                 destination_link_error);
    if (!destination_link_error) {
        const auto linked_destination_result = CopyDirectoryTree(
            tree_source, root / "linked-destination-root");
        Check(!linked_destination_result.traversal_complete &&
              linked_destination_result.issue_count != 0,
              "a symlink used as the destination root is rejected");
    } else {
        std::cout << "SKIP: destination-root symlink test unavailable: "
                  << destination_link_error.message() << '\n';
    }

    fs::remove_all(root, ec);
    if (failures != 0) return EXIT_FAILURE;
    std::cout << "All CopyJob tests passed.\n";
    return EXIT_SUCCESS;
}
