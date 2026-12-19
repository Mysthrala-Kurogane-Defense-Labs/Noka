defmodule Noka.Owner do
  @moduledoc "Isolated session owner. Start under a bounded DynamicSupervisor. An idle exit revokes the session."
  use GenServer, restart: :temporary
  def start_link(opts), do: GenServer.start_link(__MODULE__, opts)

  def init(opts) do
    state = %{
      binding: Keyword.fetch!(opts, :binding),
      idle: Keyword.get(opts, :idle, 300_000),
      model: %Noka{},
      used: %{}
    }

    {:ok, state, state.idle}
  end

  def handle_call(
        {%{"view" => view} = binding, {:frame, %{"view" => view} = m, recovery}},
        _,
        %{binding: binding} = s
      ) do
    case Noka.reduce(s.model, m, recovery) do
      {:ok, n} -> {:reply, {:ok, n.rev}, %{s | model: n}, s.idle}
      error -> {:reply, error, s, s.idle}
    end
  end

  def handle_call(
        {%{"session" => session, "tenant" => tenant, "principal" => principal, "view" => view} =
           binding,
         {:event,
          %{
            scope: %{
              "session" => session,
              "tenant" => tenant,
              "principal" => principal,
              "view" => view
            }
          } = grant, event, confirmed}},
        _,
        %{binding: binding} = s
      ) do
    case Noka.Gate.consume(s.used, grant, event, s.model.rev, confirmed) do
      {:dispatch, used} -> {:reply, :dispatch, %{s | used: used}, s.idle}
      {:retry, _} -> {:reply, :retry, s, s.idle}
      error -> {:reply, error, s, s.idle}
    end
  end

  def handle_call(_, _, s), do: {:reply, {:error, "E_DENIED"}, s, s.idle}
  def handle_info(:timeout, s), do: {:stop, :normal, s}
end
