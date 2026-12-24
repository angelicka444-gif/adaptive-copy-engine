#pragma once

#include "adaptive_copy/strategy.hpp"

#include <cstdint>
#include <filesystem>
#include <string>
#include <vector>

namespace adaptive_copy {

struct ScanOptions {
    std::uint64_t small_file_threshold_bytes{1024ULL * 1024ULL};
    std::uint64_t large_file_threshold_bytes{128ULL * 1024ULL * 1024ULL};
    bool recursive{true};
    // Bound diagnostic memory on trees containing many inaccessible entries.
    std::uint64_t maximum_retained_issues{1024};
};

struct ScanIssue {
    std::filesystem::path path;
    std::string operation;
    std::error_code error;
};

struct ScanResult {
    WorkloadSummary workload;
    bool complete{true};
    bool arithmetic_overflow{false};
    std::vector<ScanIssue> issues;
    std::uint64_t dropped_issue_count{0};
};

// Exposed to test arithmetic limits without creating an impossible disk tree.
class WorkloadAccumulator final {
public:
    explicit WorkloadAccumulator(ScanOptions options = {}) noexcept;
    bool AddFile(std::uint64_t size_bytes) noexcept;
    const WorkloadSummary& Summary() const noexcept { return summary_; }
    bool Overflowed() const noexcept { return overflowed_; }

private:
    ScanOptions options_;
    WorkloadSummary summary_{};
    bool overflowed_{false};
};

// Counts regular files only. Symbolic links are never followed. Entry errors
// mark the scan incomplete; retained diagnostics are capped by ScanOptions.
ScanResult ScanWorkload(const std::filesystem::path& root,
                        const ScanOptions& options = {});

} // namespace adaptive_copy
