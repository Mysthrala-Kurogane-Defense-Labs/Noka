defmodule Noka.ReviewLive do
  @moduledoc "Read-only LiveView for a host router with a browser pipeline."
  use Phoenix.LiveView
  @external_resource "../examples/review.ndjson"
  @frames File.stream!(@external_resource)
          |> Enum.map(fn line ->
            {:ok, m} = Noka.Wire.decode(String.trim_trailing(line))
            m
          end)

  def mount(params, _, socket) do
    resume = connected?(socket) && get_connect_params(socket)["rev"]

    count =
      cond do
        Map.has_key?(params, "filter") -> length(@frames)
        is_integer(resume) and resume in 1..length(@frames) -> resume
        true -> 1
      end

    s =
      Enum.reduce(Enum.take(@frames, count), %Noka{}, fn frame, state ->
        {:ok, next} = Noka.reduce(state, frame)
        next
      end)

    if connected?(socket) and count < length(@frames),
      do: Process.send_after(self(), :advance, 2000)

    studio_enabled =
      System.get_env("NOKA_INDUSTRIAL") != "1" and System.get_env("NOKA_STUDIO") != "0"

    {:ok, assign(socket, model: s, filter: "", studio_enabled: studio_enabled)}
  end

  def handle_params(params, _, socket),
    do: {:noreply, assign(socket, :filter, query(params))}

  defp query(%{"filter" => q}) when is_binary(q) and byte_size(q) <= 1024, do: q
  defp query(_), do: ""

  def handle_info(:advance, socket) do
    s = socket.assigns.model
    {:ok, next} = Noka.reduce(s, Enum.at(@frames, s.rev))
    if next.rev < length(@frames), do: Process.send_after(self(), :advance, 2000)
    {:noreply, assign(socket, :model, next)}
  end

  def handle_event("filter", %{"_target" => [id]} = params, socket) do
    model = socket.assigns.model
    value = params[id]

    next =
      case model.live[id] do
        {"checkbox", _} ->
          Noka.interact(model, id, %{dirty: value == "on"})

        {type, _}
        when type in ["input", "select"] and is_binary(value) and byte_size(value) <= 1024 ->
          Noka.interact(model, id, %{dirty: value})

        _ ->
          model
      end

    {:noreply, assign(socket, model: next, filter: query(params))}
  end

  def handle_event("filter", params, socket) when is_map(params),
    do: {:noreply, assign(socket, :filter, query(params))}

  def handle_event(_, _, socket), do: {:noreply, socket}

  def render(assigns) do
    ~H"""
    <main data-rev={@model.rev} data-live={Enum.join(Map.keys(@model.live), " ")}>
      <header class="page-head">
        <h1>Noka · synthetic review</h1>
        <nav :if={@studio_enabled} class="top-nav" aria-label="Views">
          <a href="/" aria-current="page">OT Review</a>
          <a href="/studio">Interactive Studio</a>
        </nav>
      </header>
      <form method="get" phx-change="filter" id="review">
        <Noka.Tree.render node={@model.root} model={@model} query={@filter} />
        <div class="noka-form-actions"><button type="submit">Apply</button> <a href="/">Reset</a></div>
      </form>
    </main>
    """
  end
end
