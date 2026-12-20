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

    if valid_binding?(state.binding) and is_integer(state.idle) and state.idle in 1..4_294_967_295 do
      {:ok, state, state.idle}
    else
      {:stop, "E_DENIED"}
    end
  end

  defp valid_binding?(binding) do
    is_map(binding) and
      Enum.all?(~w(session tenant principal view), fn key ->
        is_binary(binding[key]) and byte_size(binding[key]) in 1..256
      end) and Regex.match?(~r/\A[a-z][a-z0-9_]{0,63}\z/, binding["view"])
  end

  def handle_call(request, from, s) do
    case Process.info(self(), :message_queue_len) do
      {:message_queue_len, n} when n >= 128 -> {:stop, :normal, {:error, "E_LIMIT"}, s}
      _ -> process(request, from, s)
    end
  end

  defp process(
         {%{"view" => view} = binding, {:frame, %{"view" => view} = m, recovery}},
         _,
         %{binding: binding} = s
       ) do
    case Noka.reduce(s.model, m, recovery) do
      {:ok, n} -> {:reply, {:ok, n.rev}, %{s | model: n}, s.idle}
      error -> {:reply, error, s, s.idle}
    end
  end

  defp process(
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

  defp process(_, _, s), do: {:reply, {:error, "E_DENIED"}, s, s.idle}
  def handle_info(:timeout, s), do: {:stop, :normal, s}
end
