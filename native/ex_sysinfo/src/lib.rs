use std::sync::Mutex;

use rustler::{NifStruct, Resource, ResourceArc};
use sysinfo::{
    CpuRefreshKind, Disks, MemoryRefreshKind, Motherboard, Networks, RefreshKind, System,
};

const UNKNOWN: &str = "<unknown>";

#[derive(NifStruct)]
#[module = "ExSysinfo.Network"]
pub struct ExNetwork {
    id: i32,
    name: String,
    mac: String,
    addresses: Vec<String>,
}

#[derive(NifStruct)]
#[module = "ExSysinfo.Disk"]
pub struct ExDisk {
    id: i32,
    mount_point: String,
    name: String,
    capacity: u64,
    available: u64,
}

#[derive(NifStruct)]
#[module = "ExSysinfo.Memory"]
pub struct ExMemory {
    id: i32,
    total: u64,
    free: u64,
    available: u64,
}

#[derive(NifStruct)]
#[module = "ExSysinfo.Motherboard"]
pub struct ExMotherboard {
    id: i32,
    name: String,
    serial: String,
    vendor_name: String,
    version: String,
    tag: String,
}

#[derive(NifStruct)]
#[module = "ExSysinfo.CPU"]
pub struct ExCPU {
    id: i32,
    count: usize,
    usage: f32,
}

#[derive(NifStruct)]
#[module = "ExSysinfo.System"]
pub struct ExSystem {
    id: i32,
    hostname: String,
    uptime: u64,
    os: String,
    os_version: String,
    os_architechture: String,
}

/// First CPU reading, kept between `cpu_sample_start/0` and `cpu_sample_finish/1` while the Elixir
/// side waits (`Process.sleep/1`) for the usage to be measurable. The BEAM owns it: the GC frees
/// it with the last reference, also when the caller dies between the two calls.
pub struct CpuSampler(Mutex<System>);

#[rustler::resource_impl]
impl Resource for CpuSampler {}

mod atoms {
    rustler::atoms! {
        unavailable,
    }
}

rustler::init!("Elixir.ExSysinfo");

fn or_unknown(value: Option<String>) -> String {
    value.unwrap_or_else(|| UNKNOWN.to_owned())
}

// Everything below reads the OS (files, syscalls, WMI...) and may block: none of it may run on a
// normal scheduler. It waits rather than computes, so the dirty IO schedulers, not the dirty CPU ones.

#[rustler::nif(schedule = "DirtyIo")]
fn network() -> Vec<ExNetwork> {
    Networks::new_with_refreshed_list()
        .iter()
        .map(|(interface_name, network)| ExNetwork {
            id: 0,
            name: interface_name.to_owned(),
            mac: network.mac_address().to_string(),
            addresses: network
                .ip_networks()
                .iter()
                .map(|ip_network| ip_network.addr.to_string())
                .collect(),
        })
        .collect()
}

#[rustler::nif(schedule = "DirtyIo")]
fn disk() -> Vec<ExDisk> {
    Disks::new_with_refreshed_list()
        .list()
        .iter()
        .map(|disk| ExDisk {
            id: 0,
            name: disk.name().to_string_lossy().into_owned(),
            mount_point: disk.mount_point().to_string_lossy().into_owned(),
            capacity: disk.total_space(),
            available: disk.available_space(),
        })
        .collect()
}

#[rustler::nif(schedule = "DirtyIo")]
fn system() -> ExSystem {
    ExSystem {
        id: 0,
        uptime: System::uptime(),
        hostname: or_unknown(System::host_name()),
        os: or_unknown(System::name()),
        os_version: or_unknown(System::long_os_version()),
        os_architechture: System::cpu_arch(),
    }
}

/// `{:error, :unavailable}` when the motherboard can't be read (VMs, containers, no permission).
#[rustler::nif(schedule = "DirtyIo")]
fn motherboard() -> Result<ExMotherboard, rustler::Error> {
    let m = Motherboard::new().ok_or(rustler::Error::Term(Box::new(atoms::unavailable())))?;

    Ok(ExMotherboard {
        id: 0,
        name: or_unknown(m.name()),
        serial: or_unknown(m.serial_number()),
        vendor_name: or_unknown(m.vendor_name()),
        version: or_unknown(m.version()),
        tag: or_unknown(m.asset_tag()),
    })
}

#[rustler::nif(schedule = "DirtyIo")]
fn memory() -> ExMemory {
    // Only the memory: `new_all` reads every process of the system as well
    let s = System::new_with_specifics(
        RefreshKind::nothing().with_memory(MemoryRefreshKind::everything()),
    );

    ExMemory {
        id: 0,
        free: s.free_memory(),
        total: s.total_memory(),
        available: s.available_memory(),
    }
}

/// How long to wait between `cpu_sample_start/0` and `cpu_sample_finish/1`, in milliseconds.
/// Only reads a constant, so it stays on the normal scheduler.
#[rustler::nif]
fn cpu_update_interval_ms() -> u64 {
    sysinfo::MINIMUM_CPU_UPDATE_INTERVAL.as_millis() as u64
}

// CPU usage is the difference between two readings. Sleeping between them in here would hold a
// scheduler thread for the whole interval: the wait is done in Elixir instead, which holds nothing.
#[rustler::nif(schedule = "DirtyIo")]
fn cpu_sample_start() -> ResourceArc<CpuSampler> {
    let s =
        System::new_with_specifics(RefreshKind::nothing().with_cpu(CpuRefreshKind::everything()));

    ResourceArc::new(CpuSampler(Mutex::new(s)))
}

#[rustler::nif(schedule = "DirtyIo")]
fn cpu_sample_finish(sampler: ResourceArc<CpuSampler>) -> ExCPU {
    // A panic while it was held (caught by rustler) leaves the readings as they were: still usable
    let mut s = sampler.0.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    s.refresh_cpu_usage();

    ExCPU {
        id: 0,
        count: s.cpus().len(),
        usage: s.global_cpu_usage(),
    }
}
