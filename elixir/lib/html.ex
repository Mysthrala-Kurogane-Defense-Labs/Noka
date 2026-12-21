defmodule Noka.HTML do
  @moduledoc "Escaped offline HTML fragments."
  def render(%{root: nil}, _), do: ""

  def render(s, q) do
    q =
      case get_in(s.local, ["filter", :dirty]) do
        text when is_binary(text) -> text
        _ -> q
      end

    [
      "<form method='get'>",
      node(s.root, s, q),
      "<button>Apply</button> <a href='/'>Reset</a></form>"
    ]
    |> IO.iodata_to_binary()
  end

  defp esc(x),
    do:
      x
      |> to_string()
      |> String.replace("&", "&amp;")
      |> String.replace("<", "&lt;")
      |> String.replace(">", "&gt;")
      |> String.replace("'", "&#39;")
      |> String.replace("\"", "&quot;")

  defp node(%{"id" => id, "type" => t} = n, s, q) do
    body =
      case Map.get(n, "state", "ready") do
        "ready" -> content(t, n, s, q)
        status -> ["<p role='status'>", status, "</p>"]
      end

    ["<section id='n-", id, "' class='", t, "'>", body, "</section>"]
  end

  defp content("tabs", n, s, q),
    do:
      for(
        c <- n["children"],
        do: [
          "<details",
          attr(get_in(s.local, [c["id"], :expanded]) == true, "open"),
          "><summary>",
          c["id"],
          "</summary>",
          node(c, s, q),
          "</details>"
        ]
      )

  defp content(t, n, s, q) when t in ["stack", "grid"],
    do: Enum.map(n["children"], &node(&1, s, q))

  defp content(t, n, s, q) do
    id = n["id"]
    default = if id == "filter" and t == "input" and q != "", do: q, else: n["value"]
    v = Map.get(Map.get(s.local, id, %{}), :dirty, default)
    control(t, id, esc(n["label"]), esc(v), n["items"], q)
  end

  defp control("heading", _, l, _, _, _), do: ["<h2>", l, "</h2>"]
  defp control("text", _, l, _, _, _), do: ["<p>", l, "</p>"]
  defp control("button", _, l, _, _, _), do: ["<button disabled>", l, "</button>"]

  defp control("metric", _, l, v, _, _),
    do: ["<strong>", l, "</strong> <output aria-live='polite'>", v, "</output>"]

  defp control("input", id, l, v, _, _),
    do: ["<label>", l, " <input name='", id, "' value='", v, "'></label>"]

  defp control("checkbox", id, l, v, _, _),
    do: [
      "<label><input type='checkbox' name='",
      id,
      "'",
      attr(v == "true", "checked"),
      ">",
      l,
      "</label>"
    ]

  defp control("select", id, l, v, xs, _) do
    extra = if Enum.any?(xs, &(esc(&1) == v)), do: [], else: ["<option selected>", v, "</option>"]
    opts = for x <- xs, do: ["<option", attr(esc(x) == v, "selected"), ">", esc(x), "</option>"]
    ["<label>", l, "<select name='", id, "'>", extra, opts, "</select></label>"]
  end

  defp control("diff", _, l, _, xs, _),
    do: ["<h3>", l, "</h3><pre>", Enum.map_join(xs, "\n", &esc/1), "</pre>"]

  defp control("evidence", _, l, _, xs, q) do
    rows =
      for x <- xs,
          String.contains?(String.downcase(x), String.downcase(q)),
          do: ["<li>", esc(x), "</li>"]

    ["<h3>", l, "</h3><ul>", rows, "</ul>"]
  end

  defp control("table", _, l, _, xs, _), do: table(l, xs)

  defp control(t, _, l, _, xs, _) when t in ["line", "bar"] do
    {zero, coords} = geometry(t, xs)

    curve =
      if t == "line" and coords != [],
        do: [
          "<polyline stroke='currentColor' stroke-width='3' stroke-linejoin='round' fill='none' points='",
          points(coords),
          "'/>"
        ],
        else: []

    [
      "<figure><svg aria-hidden='true' viewBox='0 0 500 200' fill='currentColor'>",
      "<path d='M5 #{zero}H495' stroke='currentColor' opacity='.35'/>",
      curve,
      Enum.map(coords, &mark(t, &1, zero)),
      "</svg>",
      table(l, xs),
      "</figure>"
    ]
  end

  def geometry(kind, values) do
    {low, high} = Enum.reduce(values, {0, 0}, fn y, {a, b} -> {min(y, a), max(y, b)} end)
    scale = fn v -> 185 - div((v - low) * 170, max(high - low, 1)) end
    count = length(values)

    coords =
      Enum.with_index(values, fn value, i ->
        x = position(kind, i, count)
        {x, scale.(value), max(1, div(360, count)), value}
      end)

    {scale.(0), coords}
  end

  defp position("line", _, 1), do: 250
  defp position("line", i, n), do: 10 + div(i * 480, n - 1)
  defp position("bar", i, n), do: 10 + div(i * 480, n) + div(60, n)

  def points(coords), do: Enum.map_join(coords, " ", fn {x, y, _, _} -> "#{x},#{y}" end)

  defp mark("line", {x, y, _, value}, _),
    do: "<circle cx='#{x}' cy='#{y}' r='4'><title>#{value}</title></circle>"

  defp mark("bar", {x, y, w, value}, zero) when is_integer(y) and is_integer(zero),
    do:
      "<rect x='#{x}' y='#{min(y, zero)}' width='#{w}' height='#{abs(y - zero)}' rx='3'><title>#{value}</title></rect>"

  def coordinates(xs) do
    max_y = xs |> Enum.map(&abs/1) |> Enum.max(fn -> 1 end) |> max(1)
    count = length(xs)

    Enum.with_index(xs, fn y, i ->
      {10 + div(i * 480, count), div(90 * y, max_y), max(1, div(360, count))}
    end)
  end

  defp table(l, xs) do
    rows = Enum.map(xs, &["<tr><td>", esc(&1), "</td></tr>"])
    ["<table><caption>", l, "</caption><tbody>", rows, "</tbody></table>"]
  end

  defp attr(true, key), do: " " <> key
  defp attr(false, _), do: ""
end
