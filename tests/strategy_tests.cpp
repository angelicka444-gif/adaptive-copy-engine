#include "adaptive_copy/strategy.hpp"
#include <cstdlib>
#include <iostream>
#include <string>
using namespace adaptive_copy;
namespace {int failures=0;void Check(bool ok,const std::string& n){if(!ok){++failures;std::cerr<<"FAIL: "<<n<<'\n';}else std::cout<<"PASS: "<<n<<'\n';}WorkloadSummary Small(std::uint64_t n=20000){return {n,n*16ULL*1024ULL,n,0};}HostResources Host(){return {8,8ULL*1024ULL*1024ULL*1024ULL};}}
int main(){
auto e=StrategyPlanner::Build({StorageKind::hdd,"a"},{StorageKind::hdd,"b"},{},Host());Check(!e.has_work&&e.strategy==TransferStrategy::no_op&&e.io_queue_depth==0,"empty workload");
auto h=StrategyPlanner::Build({StorageKind::hdd,"a"},{StorageKind::hdd,"a"},{20,2ULL*1024*1024,2,0},Host());Check(h.strategy==TransferStrategy::same_spindle_staged&&h.io_queue_depth==1,"same HDD");
auto hh=StrategyPlanner::Build({StorageKind::hdd,"a"},{StorageKind::hdd,"b"},{20,2ULL*1024*1024,2,0},Host());Check(hh.strategy==TransferStrategy::independent_read_write&&hh.io_queue_depth==2,"separate HDD");
auto n=StrategyPlanner::Build({StorageKind::nvme_ssd,"a"},{StorageKind::nvme_ssd,"b"},{10,4ULL*1024*1024*1024,0,3},Host());Check(n.strategy==TransferStrategy::async_pipeline&&n.io_queue_depth==4,"separate NVMe");
auto sn=StrategyPlanner::Build({StorageKind::nvme_ssd,"a"},{StorageKind::nvme_ssd,"a"},{10,4ULL*1024*1024*1024,0,3},Host());Check(sn.strategy==TransferStrategy::same_device_bounded&&sn.io_queue_depth==2,"same NVMe");
auto sm=StrategyPlanner::Build({StorageKind::sata_ssd,"a"},{StorageKind::nvme_ssd,"b"},Small(),Host());Check(sm.workload==WorkloadClass::many_small_files&&sm.strategy==TransferStrategy::metadata_bounded&&sm.metadata_workers==4,"small files SSD");
auto sh=StrategyPlanner::Build({StorageKind::hdd,"a"},{StorageKind::sata_ssd,"b"},Small(),Host());Check(sh.metadata_workers==1,"small files HDD");
auto net=StrategyPlanner::Build({StorageKind::network,""},{StorageKind::nvme_ssd,"b"},{100,8ULL*1024*1024,10,2},Host());Check(net.strategy==TransferStrategy::network_bounded&&net.io_queue_depth<=2,"network");
auto u=StrategyPlanner::Build({StorageKind::unknown,""},{StorageKind::unknown,""},{100,8ULL*1024*1024,10,2},Host());Check(u.strategy==TransferStrategy::conservative_single_queue&&u.topology==DeviceTopology::unknown&&u.io_queue_depth==1,"unknown topology");
auto m=StrategyPlanner::Build({StorageKind::nvme_ssd,"a"},{StorageKind::nvme_ssd,"b"},{10,512ULL*1024*1024,0,4},{16,0});Check(m.memory_was_unknown&&m.conservative&&m.total_buffer_budget_bytes<=256ULL*1024,"unknown RAM");
auto low=StrategyPlanner::Build({StorageKind::nvme_ssd,"a"},{StorageKind::nvme_ssd,"b"},{10,512ULL*1024*1024,0,4},{16,512ULL*1024});Check(low.io_queue_depth==1&&low.buffer_bytes_per_io_slot<=low.total_buffer_budget_bytes,"low RAM");
auto bad=StrategyPlanner::Build({StorageKind::sata_ssd,"a"},{StorageKind::nvme_ssd,"b"},{10,1000,8,8},Host());Check(!bad.input_valid&&bad.strategy==TransferStrategy::conservative_single_queue&&bad.io_queue_depth==1,"invalid counters");
PlannerLimits lim;lim.max_io_queue_depth=2;lim.max_metadata_workers=2;auto cap=StrategyPlanner::Build({StorageKind::nvme_ssd,"a"},{StorageKind::nvme_ssd,"b"},Small(),Host(),lim);Check(cap.io_queue_depth<=2&&cap.metadata_workers<=2,"configured caps");
PlannerLimits zero;zero.min_buffer_per_io_bytes=0;auto z=StrategyPlanner::Build({StorageKind::unknown,""},{StorageKind::unknown,""},{10,1000,8,8},Host(),zero);Check(z.total_buffer_budget_bytes>=1&&z.buffer_bytes_per_io_slot>=1,"nonzero fallback buffer");
PlannerLimits hard;hard.min_buffer_per_io_bytes=1024ULL*1024;hard.max_buffer_budget_bytes=1024ULL*1024;auto hc=StrategyPlanner::Build({StorageKind::nvme_ssd,"a"},{StorageKind::nvme_ssd,"b"},{10,1024ULL*1024,0,2},{8,12ULL*1024*1024},hard);Check(hc.total_buffer_budget_bytes<=hard.max_buffer_budget_bytes,"hard buffer cap");
PlannerLimits minAboveHardCap;minAboveHardCap.min_buffer_per_io_bytes=1024ULL*1024;minAboveHardCap.max_buffer_budget_bytes=512ULL*1024;auto strictCap=StrategyPlanner::Build({StorageKind::nvme_ssd,"a"},{StorageKind::nvme_ssd,"b"},{10,1024ULL*1024,0,2},{8,1024ULL*1024},minAboveHardCap);Check(strictCap.total_buffer_budget_bytes<=minAboveHardCap.max_buffer_budget_bytes,"hard cap wins when configured minimum is larger");
if(failures)return EXIT_FAILURE;std::cout<<"All strategy-planner tests passed.\n";return EXIT_SUCCESS;}
