defmodule Noka.MixProject do
  use Mix.Project

  def project do
    [
      app: :noka,
      version: "1.0.0",
      elixir: "~> 1.18",
      package: [licenses: ["Apache-2.0"]],
      deps: deps(),
      elixirc_paths: if(System.get_env("NOKA_WEB") == "1", do: ["lib", "web"], else: ["lib"])
    ]
  end

  def application, do: [extra_applications: [:logger]]

  defp deps do
    if System.get_env("NOKA_WEB") == "1" do
      [
        {:phoenix_live_view, "~> 1.1"},
        {:phoenix, "~> 1.8"},
        {:bandit, "~> 1.7"},
        {:jason, "~> 1.4"},
        {:sobelow, "~> 0.14", only: :dev, runtime: false}
      ]
    else
      []
    end ++
      [
        {:credo, "~> 1.7", only: :dev, runtime: false},
        {:dialyxir, "~> 1.4", only: :dev, runtime: false}
      ]
  end
end
