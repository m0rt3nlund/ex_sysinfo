use sysinfo::System;

rustler::atoms! {
    ok,
    error,
}

rustler::init!("Elixir.ExSysinfo"); // ← remove the deprecated list to silence the warning

#[rustler::nif]
fn cpu_usage() -> f32 {
    let mut sys = System::new();
    let mut cpu_usage = Vec::new();

    sys.refresh_cpu_usage(); // Refreshing CPU usage.
    for cpu in sys.cpus() {
        cpu_usage.push(cpu.cpu_usage());
    }

    let sum: f32 = cpu_usage.iter().sum();

    return sum;
}
