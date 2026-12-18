defmodule ExSysinfo do
  @moduledoc """
  System information (CPU, memory, disks, network, motherboard, OS) read by the Rust
  [`sysinfo`](https://crates.io/crates/sysinfo) crate.

  Every call reads the OS on a dirty IO scheduler, never on a normal one.
  """

  version = Mix.Project.config()[:version]

  use RustlerPrecompiled,
    otp_app: :ex_sysinfo,
    crate: "ex_sysinfo",
    force_build: System.get_env("RUSTLER_COMPILE_EXSYSINFO") in ["1", "true"],
    base_url: "https://github.com/m0rt3nlund/ex_sysinfo/releases/download/nif-v#{version}",
    nif_versions: ["2.15", "2.16"],
    version: version

  @doc "Motherboard, `{:error, :unavailable}` where it can't be read (VMs, containers, no permission)."
  @spec motherboard() :: ExSysinfo.Motherboard.t() | {:error, :unavailable}
  def motherboard(), do: :erlang.nif_error(:nif_not_loaded)

  @doc "Network interfaces with their MAC and IP addresses."
  @spec network() :: [ExSysinfo.Network.t()]
  def network(), do: :erlang.nif_error(:nif_not_loaded)

  @doc "Mounted disks, sizes in bytes."
  @spec disk() :: [ExSysinfo.Disk.t()]
  def disk(), do: :erlang.nif_error(:nif_not_loaded)

  @doc "Memory, in bytes."
  @spec memory() :: ExSysinfo.Memory.t()
  def memory(), do: :erlang.nif_error(:nif_not_loaded)

  @doc "Host name, uptime (seconds) and OS."
  @spec system() :: ExSysinfo.System.t()
  def system(), do: :erlang.nif_error(:nif_not_loaded)

  @doc """
  CPU count and global usage (%).

  Usage is the difference between two readings, so this takes about 200 ms: the caller
  sleeps in between (`Process.sleep/1`), no scheduler thread is held while it waits.
  """
  @spec cpu() :: ExSysinfo.CPU.t()
  def cpu() do
    sampler = cpu_sample_start()
    Process.sleep(cpu_update_interval_ms())
    cpu_sample_finish(sampler)
  end

  @doc false
  def cpu_update_interval_ms(), do: :erlang.nif_error(:nif_not_loaded)
  @doc false
  def cpu_sample_start(), do: :erlang.nif_error(:nif_not_loaded)
  @doc false
  def cpu_sample_finish(_sampler), do: :erlang.nif_error(:nif_not_loaded)
end
