#pragma once
#include <cstdint>
#include <string>
#include <vector>
namespace adaptive_copy {
enum class StorageKind { hdd, sata_ssd, nvme_ssd, removable_flash, network, unknown };
enum class DeviceTopology { same_physical_device, separate_physical_devices, unknown };
enum class WorkloadClass { empty, many_small_files, large_file_stream, mixed };
enum class TransferStrategy { no_op, same_spindle_staged, same_device_bounded, independent_read_write, async_pipeline, network_bounded, metadata_bounded, conservative_single_queue };
struct DeviceEndpoint { StorageKind kind{StorageKind::unknown}; std::string physical_id; };
struct WorkloadSummary { std::uint64_t file_count{0}, total_bytes{0}, small_file_count{0}, large_file_count{0}; };
struct HostResources { std::uint32_t logical_processors{1}; std::uint64_t available_memory_bytes{0}; };
struct PlannerLimits { std::uint32_t max_io_queue_depth{8}, max_metadata_workers{4}; std::uint64_t max_buffer_budget_bytes{64ULL*1024ULL*1024ULL}, min_buffer_per_io_bytes{64ULL*1024ULL}, unknown_memory_budget_bytes{256ULL*1024ULL}, small_file_threshold_bytes{1024ULL*1024ULL}, large_file_threshold_bytes{128ULL*1024ULL*1024ULL}; };
struct CopyPlan { bool has_work{false}, input_valid{true}, conservative{true}, memory_was_unknown{false}; DeviceTopology topology{DeviceTopology::unknown}; WorkloadClass workload{WorkloadClass::empty}; TransferStrategy strategy{TransferStrategy::no_op}; std::uint32_t io_queue_depth{0}, metadata_workers{0}; std::uint64_t total_buffer_budget_bytes{0}, buffer_bytes_per_io_slot{0}; std::vector<std::string> rationale; };
class StrategyPlanner final { public: static CopyPlan Build(const DeviceEndpoint&,const DeviceEndpoint&,const WorkloadSummary&,const HostResources&,const PlannerLimits& = {}); };
const char* ToString(StorageKind) noexcept; const char* ToString(DeviceTopology) noexcept; const char* ToString(WorkloadClass) noexcept; const char* ToString(TransferStrategy) noexcept;
}
