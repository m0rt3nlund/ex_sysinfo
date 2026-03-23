defmodule ExSysinfo do
  @moduledoc """
  Documentation for `ExSysinfo`.
  """

  version = Mix.Project.config()[:version]

  use RustlerPrecompiled,
    otp_app: :ex_sysinfo,
    force_build: System.get_env("RUSTLER_COMPILE_EXSYSINFO") in ["1", "true"],
    base_url: "https://github.com/m0rt3nlund/ex_sysinfo/releases/download/v#{version}",
    version: version

  def motherboard(), do: :erlang.nif_error(:nif_not_loaded)
  def network(), do: :erlang.nif_error(:nif_not_loaded)
  def disk(), do: :erlang.nif_error(:nif_not_loaded)
  def memory(), do: :erlang.nif_error(:nif_not_loaded)
  def cpu(), do: :erlang.nif_error(:nif_not_loaded)
  def system(), do: :erlang.nif_error(:nif_not_loaded)
end
