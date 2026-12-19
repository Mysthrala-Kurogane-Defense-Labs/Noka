defmodule Noka.ReviewLive do
  @moduledoc "Read-only LiveView for a host router with a browser pipeline."
  use Phoenix.LiveView
  @external_resource "../examples/review.ndjson"
  @frames File.stream!(@external_resource)
          |> Enum.map(fn line ->
            {:ok, m} = Noka.Wire.decode(String.trim_trailing(line))
            m
          end)
  def mount(_, _, socket) do
    {:ok, s} = Noka.reduce(%Noka{}, hd(@frames))
    if connected?(socket), do: Process.send_after(self(), :advance, 2000)
    {:ok, assign(socket, model: s, filter: "")}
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

  def handle_event("filter", %{"filter" => q}, socket) when is_binary(q) and byte_size(q) <= 1024,
    do: {:noreply, assign(socket, :filter, q)}

  def handle_event(_, _, socket), do: {:noreply, socket}

  def render(assigns) do
    [title, field, count, records, trend | notes] = assigns.model.root["children"]

    assigns =
      assign(assigns,
        title: title,
        field: field,
        count: count,
        records: records,
        trend: trend,
        notes: notes
      )

    ~H"""
    <main>
    <h1>{@title["label"]}</h1>
    <form method="get" phx-change="filter">
    <label>{@field["label"]}<input id="filter" name="filter" value={@filter} maxlength="1024"/></label>
    <button>Apply</button><a href="?filter=">Reset</a>
    </form>
    <output aria-live="polite">{@count["label"]} {@count["value"]}</output>
    <h2>{@records["label"]}</h2>
    <ul><li :for={item <- @records["items"]} :if={String.contains?(String.downcase(item),String.downcase(@filter))}>{item}</li></ul>
    <figure><svg viewBox="0 0 500 200" aria-hidden="true"><polyline fill="none" stroke="currentColor" points={points(@trend["items"])}/></svg>
    <table><caption>{@trend["label"]}</caption><tbody><tr :for={v <- @trend["items"]}><td>{v}</td></tr></tbody></table></figure>
    <p :for={note <- @notes}>{note["label"]}</p>
    </main>
    """
  end

  defp points(xs),
    do:
      Enum.with_index(xs) |> Enum.map_join(" ", fn {y, i} -> "#{10 + 100 * i},#{190 - 3 * y}" end)
end
