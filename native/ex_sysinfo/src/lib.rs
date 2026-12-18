use rustler::Encoder;
use rustler::{Env, NifResult, NifStruct, Term};
use sysinfo::{CpuRefreshKind, Disks, MemoryRefreshKind, Motherboard, Networks, RefreshKind, System};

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

rustler::atoms! {
    ok,
    error,
}

rustler::init!("Elixir.ExSysinfo");

#[rustler::nif(schedule = "DirtyIo")]
fn network<'a>(env: Env<'a>) -> NifResult<Term<'a>> {
    let mut network_list = Vec::new();
    let networks = Networks::new_with_refreshed_list();
    for (interface_name, network) in &networks {
        let mut addresses = Vec::new();

        for ip_network in network.ip_networks() {
            addresses.push(ip_network.addr.to_string())
        }

        let network_information = ExNetwork {
            id: 0,
            name: interface_name.to_owned(),
            mac: network.mac_address().to_string(),
            addresses: addresses,
        };

        network_list.push(network_information);
    }

    Ok(network_list.encode(env))
}

#[rustler::nif(schedule = "DirtyIo")]
fn disk<'a>(env: Env<'a>) -> NifResult<Term<'a>> {
    let mut disk_list = Vec::new();
    let disks = Disks::new_with_refreshed_list();
    for disk in disks.list() {
        let disk_information = ExDisk {
            id: 0,
            name: disk.name().to_string_lossy().into_owned(),
            mount_point: disk.mount_point().to_string_lossy().into_owned(),
            capacity: disk.total_space(),
            available: disk.available_space(),
        };

        disk_list.push(disk_information);
    }

    Ok(disk_list.encode(env))
}

#[rustler::nif(schedule = "DirtyIo")]
fn system<'a>(env: Env<'a>) -> NifResult<Term<'a>> {
    let os = ExSystem {
        id: 0,
        uptime: System::uptime(),
        hostname: System::host_name().unwrap_or_else(|| "<unknown>".to_owned()),
        os: System::name().unwrap_or_else(|| "<unknown>".to_owned()),
        os_version: System::long_os_version().unwrap_or_else(|| "<unknown>".to_owned()),
        os_architechture: System::cpu_arch(),
    };

    Ok(os.encode(env))
}

#[rustler::nif(schedule = "DirtyIo")]
fn motherboard<'a>(env: Env<'a>) -> NifResult<Term<'a>> {
    if let Some(m) = Motherboard::new() {
        let motherboard = ExMotherboard {
            id: 0,
            name: m.name().unwrap_or_else(|| "<unknown>".to_owned()),
            serial: m.serial_number().unwrap_or_else(|| "<unknown>".to_owned()),
            vendor_name: m.vendor_name().unwrap_or_else(|| "<unknown>".to_owned()),
            version: m.version().unwrap_or_else(|| "<unknown>".to_owned()),
            tag: m.asset_tag().unwrap_or_else(|| "<unknown>".to_owned()),
        };
        Ok(motherboard.encode(env))
    } else {
        Err(rustler::Error::Term(Box::new(
            "Unable to retrive information about motherboard",
        )))
    }
}

#[rustler::nif(schedule = "DirtyCpu")]
fn memory<'a>(env: Env<'a>) -> NifResult<Term<'a>> {
    // Only the memory: `new_all` reads every process of the system as well
    let s = System::new_with_specifics(RefreshKind::nothing().with_memory(MemoryRefreshKind::everything()));
    let memory = ExMemory {
        id: 0,
        free: s.free_memory(),
        total: s.total_memory(),
        available: s.available_memory(),
    };
    Ok(memory.encode(env))
}

// Waits for the CPU usage to be measured (`MINIMUM_CPU_UPDATE_INTERVAL`, 200 ms): on a normal scheduler that would hold it, and every
// process that runs on it, for as long. All of these run on the dirty schedulers, they read the system and take their time.
#[rustler::nif(schedule = "DirtyCpu")]
fn cpu<'a>(env: Env<'a>) -> NifResult<Term<'a>> {
    let mut s =
        System::new_with_specifics(RefreshKind::nothing().with_cpu(CpuRefreshKind::everything()));
    std::thread::sleep(sysinfo::MINIMUM_CPU_UPDATE_INTERVAL);
    s.refresh_cpu_usage();
    let motherboard = ExCPU {
        id: 0,
        count: s.cpus().len(),
        usage: s.global_cpu_usage(),
    };
    Ok(motherboard.encode(env))
}
