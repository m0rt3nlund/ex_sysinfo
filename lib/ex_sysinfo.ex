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

  def cpu_usage(), do: :erlang.nif_error(:nif_not_loaded)
end
