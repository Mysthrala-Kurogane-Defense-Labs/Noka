defmodule Noka.Sessions do
  @moduledoc "Bounded supervision for authenticated session owners."
  use DynamicSupervisor

  def start_link(opts) do
    {sup_opts, init_opts} = Keyword.split(opts, [:name])
    DynamicSupervisor.start_link(__MODULE__, init_opts, sup_opts)
  end

  @impl true
  def init(opts) do
    DynamicSupervisor.init(strategy: :one_for_one, max_children: Keyword.get(opts, :limit, 128))
  end

  def open(supervisor, opts) do
    case DynamicSupervisor.start_child(supervisor, {Noka.Owner, opts}) do
      {:error, :max_children} -> {:error, "E_LIMIT"}
      result -> result
    end
  end

  def close(supervisor, owner), do: DynamicSupervisor.terminate_child(supervisor, owner)
end
