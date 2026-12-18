defmodule ExSysinfo.MixProject do
  use Mix.Project

  @version "0.1.3"

  def project do
    [
      app: :ex_sysinfo,
      version: @version,
      elixir: "~> 1.19",
      start_permanent: Mix.env() == :prod,
      description: description(),
      package: package(),
      deps: deps()
    ]
  end

  # Run "mix help compile.app" to learn about applications.
  def application do
    [
      extra_applications: [:logger]
    ]
  end

  # Run "mix help deps" to learn about dependencies.
  defp deps do
    [
      {:rustler_precompiled, "~> 0.8"},
      {:rustler, "~> 0.37.0", optional: true},
      {:typed_struct, "~> 0.2"},
      {:ex_doc, "~> 0.21.2", only: :dev, runtime: false}
    ]
  end

  defp description do
    """
    System information (CPU, memory, disks, network, motherboard, OS) through a Rust NIF.
    """
  end

  defp package do
    [
      files: [
        "lib",
        "native/ex_sysinfo/src",
        "native/ex_sysinfo/Cargo.toml",
        "native/ex_sysinfo/Cargo.lock",
        "native/ex_sysinfo/.cargo",
        "checksum-*.exs",
        "mix.exs",
        "README*",
        "LICENSE*"
      ],
      maintainers: ["Morten Lund"],
      links: %{"GitHub" => "https://github.com/m0rt3nlund/ex_sysinfo"}
    ]
  end
end
