defmodule ExSysinfoTest do
  use ExUnit.Case, async: true

  test "system" do
    assert %ExSysinfo.System{hostname: hostname, uptime: uptime} = ExSysinfo.system()
    assert is_binary(hostname)
    assert is_integer(uptime)
  end

  test "memory" do
    assert %ExSysinfo.Memory{total: total, available: available} = ExSysinfo.memory()
    assert total > 0
    assert available <= total
  end

  test "cpu" do
    assert %ExSysinfo.CPU{count: count, usage: usage} = ExSysinfo.cpu()
    assert count > 0
    assert usage >= 0.0
  end

  test "a CPU sample is dropped with its last reference" do
    sampler = ExSysinfo.cpu_sample_start()
    assert is_reference(sampler)
    assert %ExSysinfo.CPU{} = ExSysinfo.cpu_sample_finish(sampler)
    # Usable again: the readings stay in the resource until the GC frees it
    assert %ExSysinfo.CPU{} = ExSysinfo.cpu_sample_finish(sampler)
  end

  test "disk" do
    assert [%ExSysinfo.Disk{} | _] = ExSysinfo.disk()
  end

  test "network" do
    assert Enum.all?(ExSysinfo.network(), &match?(%ExSysinfo.Network{}, &1))
  end

  test "motherboard" do
    assert match?(%ExSysinfo.Motherboard{}, ExSysinfo.motherboard()) or
             ExSysinfo.motherboard() == {:error, :unavailable}
  end

  test "a bad argument raises instead of crashing the VM" do
    assert_raise ArgumentError, fn -> ExSysinfo.cpu_sample_finish(make_ref()) end
  end
end
