defmodule Noka.HTML do
  @moduledoc "Escaped offline HTML renderer for validated Noka sessions."

  def render(s, query \\ ""), do: render_with(s, query: query, wrap_form: true)

  def render_fragment(s, opts \\ []), do: render_with(s, Keyword.put(opts, :wrap_form, false))

  def render_with(%{root: nil}, _opts), do: ""

  def render_with(s, opts) do
    query = Keyword.get(opts, :query, "")
    allowed = Keyword.get(opts, :allowed_actions, MapSet.new())
    wrap_form = Keyword.get(opts, :wrap_form, false)
    reset_href = Keyword.get(opts, :reset_href, "/")

    fallback =
      case get_in(s.local, ["filter", :dirty]) do
        text when is_binary(text) -> String.downcase(text)
        _ -> String.downcase(query)
      end

    filters = collect_filters(s.root, s, query, %{})
    ctx = %{s: s, query: query, allowed: allowed, filters: filters, fallback: fallback}
    body = node_html(s.root, ctx)
    live = s.live |> Map.keys() |> Enum.sort() |> Enum.join(" ")

    wrapped =
      if wrap_form do
        [
          "<form method='get' data-live='",
          live,
          "'>",
          body,
          "<div class='noka-form-actions'><button type='submit'>Apply</button> <a href='",
          esc(reset_href),
          "'>Reset</a></div></form>"
        ]
      else
        [
          "<div class='noka-view' data-rev='",
          Integer.to_string(s.rev),
          "' data-live='",
          live,
          "'>",
          body,
          "</div>"
        ]
      end

    IO.iodata_to_binary(wrapped)
  end

  def collect_filters(node, s, query), do: collect_filters(node, s, query, %{})

  defp collect_filters(%{"id" => id, "type" => t} = n, s, query, acc)
       when t in ["input", "select"] do
    val = filter_value(id, n, s, query)
    put_filter(acc, id, n["filter_target"], val)
  end

  defp collect_filters(%{"children" => xs}, s, query, acc),
    do: Enum.reduce(xs, acc, &collect_filters(&1, s, query, &2))

  defp collect_filters(_, _, _, acc), do: acc

  defp filter_value(id, n, s, query) do
    case get_in(s.local, [id, :dirty]) do
      text when is_binary(text) -> text
      _ when id == "filter" and query != "" -> query
      _ -> to_string(n["value"] || "")
    end
  end

  defp put_filter(acc, _id, _target, ""), do: acc

  defp put_filter(acc, _id, target, val) when is_binary(target),
    do: Map.put(acc, target, String.downcase(val))

  defp put_filter(acc, "filter", _, val), do: Map.put(acc, "*", String.downcase(val))
  defp put_filter(acc, _, _, _), do: acc

  defp active_needle(id, ctx) do
    Map.get(ctx.filters, id) || Map.get(ctx.filters, "*") || ctx.fallback
  end

  defp esc(x) do
    x
    |> to_string()
    |> String.replace("&", "&amp;")
    |> String.replace("<", "&lt;")
    |> String.replace(">", "&gt;")
    |> String.replace("'", "&#39;")
    |> String.replace("\"", "&quot;")
  end

  defp node_html(%{"id" => id, "type" => t} = n, ctx) do
    body =
      case Map.get(n, "state", "ready") do
        "ready" -> content(t, n, ctx)
        status -> ["<p role='status'>", status, "</p>"]
      end

    aria =
      if t in ["stack", "grid", "tabs"] and is_binary(n["label"]) and n["label"] != "" do
        [" aria-label='", esc(n["label"]), "'"]
      else
        []
      end

    ["<section id='n-", id, "' class='", t, "'", aria, ">", body, "</section>"]
  end

  defp content("tabs", %{"id" => id, "children" => children}, ctx) do
    Enum.map(children, fn c ->
      key = c["id"]
      title = if is_binary(c["label"]) and c["label"] != "", do: esc(c["label"]), else: key
      open = tab_open?(ctx.s, id, key)

      [
        "<details id='tab-",
        key,
        "'",
        attr(open, "open"),
        "><summary>",
        title,
        "</summary>",
        node_html(c, ctx),
        "</details>"
      ]
    end)
  end

  defp content(t, %{"children" => children}, ctx) when t in ["stack", "grid"],
    do: Enum.map(children, &node_html(&1, ctx))

  defp content(t, n, ctx) do
    id = n["id"]

    default =
      if id == "filter" and t == "input" and ctx.query != "", do: ctx.query, else: n["value"]

    v = Map.get(Map.get(ctx.s.local, id, %{}), :dirty, default)
    control(t, n, esc(n["label"]), esc(v), ctx)
  end

  defp tab_open?(s, tabs_id, child_id) do
    case get_in(s.local, [tabs_id, :expanded]) do
      %MapSet{} = set -> MapSet.member?(set, child_id)
      _ -> get_in(s.local, [child_id, :expanded]) == true
    end
  end

  defp control("heading", _, l, _, _), do: ["<h2>", l, "</h2>"]
  defp control("text", _, l, _, _), do: ["<p>", l, "</p>"]

  defp control("button", %{"id" => id, "action" => action} = n, l, _, ctx) do
    object = n["object"] || id
    allowed = allowed?(ctx.allowed, action, object)

    [
      "<button type='button' data-noka-action='",
      action,
      "' data-noka-object='",
      object,
      "' data-noka-node='",
      id,
      "'",
      attr(not allowed, "disabled"),
      ">",
      l,
      "</button>"
    ]
  end

  defp control("button", _, l, _, _), do: ["<button type='button' disabled>", l, "</button>"]

  defp control("metric", n, l, v, _) do
    unit =
      case n["unit"] do
        u when is_binary(u) and u != "" -> [" <span class='metric-unit'>", esc(u), "</span>"]
        _ -> []
      end

    [
      "<strong>",
      l,
      "</strong> <div class='metric-value'><output aria-live='polite'>",
      v,
      "</output>",
      unit,
      "</div>"
    ]
  end

  defp control("input", %{"id" => id} = n, l, v, _) do
    ph =
      case n["placeholder"] do
        p when is_binary(p) and p != "" -> [" placeholder='", esc(p), "'"]
        _ -> []
      end

    [
      "<label>",
      l,
      " <input id='field-",
      id,
      "' name='",
      id,
      "' value='",
      v,
      "'",
      ph,
      filter_attr(id, n),
      "></label>"
    ]
  end

  defp control("checkbox", %{"id" => id}, l, v, _) do
    [
      "<label><input id='field-",
      id,
      "' type='checkbox' name='",
      id,
      "'",
      attr(v == "true", "checked"),
      ">",
      l,
      "</label>"
    ]
  end

  defp control("select", %{"id" => id, "items" => xs} = n, l, v, _) do
    extra = if Enum.any?(xs, &(esc(&1) == v)), do: [], else: ["<option selected>", v, "</option>"]
    opts = for x <- xs, do: ["<option", attr(esc(x) == v, "selected"), ">", esc(x), "</option>"]

    [
      "<label>",
      l,
      "<select id='field-",
      id,
      "' name='",
      id,
      "'",
      filter_attr(id, n),
      ">",
      extra,
      opts,
      "</select></label>"
    ]
  end

  defp control("diff", %{"items" => xs}, l, _, _),
    do: ["<h3>", l, "</h3><pre>", Enum.map_join(xs, "\n", &esc/1), "</pre>"]

  defp control("evidence", %{"id" => id, "items" => xs}, l, _, ctx) do
    needle = active_needle(id, ctx)

    rows =
      for x <- xs do
        hidden = needle != "" and not String.contains?(String.downcase(x), needle)
        ["<li", attr(hidden, "hidden"), ">", esc(x), "</li>"]
      end

    ["<h3>", l, "</h3><ul>", rows, "</ul>"]
  end

  defp control("table", %{"id" => id, "columns" => cols, "rows" => rows}, l, _, ctx) do
    needle = active_needle(id, ctx)
    head = Enum.map(cols, &["<th scope='col'>", esc(&1), "</th>"])

    body =
      Enum.map(rows, fn row ->
        matches =
          needle == "" or Enum.any?(row, &String.contains?(String.downcase(&1), needle))

        cells = Enum.map(row, &["<td>", esc(&1), "</td>"])
        ["<tr", attr(not matches, "hidden"), ">", cells, "</tr>"]
      end)

    [
      "<div class='table-scroll'><table><caption>",
      l,
      "</caption><thead><tr>",
      head,
      "</tr></thead><tbody>",
      body,
      "</tbody></table></div>"
    ]
  end

  defp control("table", %{"id" => id, "items" => xs}, l, _, ctx) do
    needle = active_needle(id, ctx)
    simple_table(l, xs, needle)
  end

  defp control(t, %{"items" => xs} = n, l, _, _) when t in ["line", "bar"] do
    unit = n["unit"] || ""
    labels = n["labels"]
    {zero, coords} = geometry(t, xs)
    unit_suffix = if unit == "", do: "", else: " " <> esc(unit)

    curve =
      if t == "line" and coords != [] do
        [
          "<polyline stroke='currentColor' stroke-width='3' stroke-linejoin='round' fill='none' points='",
          points(coords),
          "'/>"
        ]
      else
        []
      end

    marks =
      coords
      |> Enum.with_index()
      |> Enum.map(fn {coord, idx} ->
        tip = chart_tip(labels, idx, elem(coord, 3), unit_suffix)
        mark(t, coord, zero, tip)
      end)

    axis =
      case labels do
        [_ | _] ->
          [
            "<div class='chart-axis' aria-hidden='true'>",
            Enum.map(labels, &["<span>", esc(&1), "</span>"]),
            "</div>"
          ]

        _ ->
          []
      end

    [
      "<figure><svg aria-hidden='true' viewBox='0 0 500 200' fill='currentColor'>",
      "<path d='M5 #{zero}H495' stroke='currentColor' opacity='.35'/>",
      curve,
      marks,
      "</svg>",
      axis,
      chart_table(l, unit, labels, xs),
      "</figure>"
    ]
  end

  defp chart_tip(labels, idx, value, unit_suffix) when is_list(labels) do
    case Enum.at(labels, idx) do
      nil -> "#{value}#{unit_suffix}"
      lbl -> "#{esc(lbl)}: #{value}#{unit_suffix}"
    end
  end

  defp chart_tip(_, _, value, unit_suffix), do: "#{value}#{unit_suffix}"

  defp chart_table(label, unit, labels, xs) do
    caption = if unit == "", do: label, else: [label, " (", esc(unit), ")"]

    if is_list(labels) do
      val_head = if unit == "", do: "Value", else: ["Value (", esc(unit), ")"]

      rows =
        Enum.zip_with(labels, xs, fn lbl, val ->
          ["<tr><th scope='row'>", esc(lbl), "</th><td>", esc(val), "</td></tr>"]
        end)

      [
        "<table><caption>",
        caption,
        "</caption><thead><tr><th scope='col'>Point</th><th scope='col'>",
        val_head,
        "</th></tr></thead><tbody>",
        rows,
        "</tbody></table>"
      ]
    else
      simple_table(caption, xs, "")
    end
  end

  defp simple_table(label, xs, needle) do
    rows =
      Enum.map(xs, fn x ->
        plain = to_string(x)
        hidden = needle != "" and not String.contains?(String.downcase(plain), needle)
        ["<tr", attr(hidden, "hidden"), "><td>", esc(x), "</td></tr>"]
      end)

    ["<table><caption>", label, "</caption><tbody>", rows, "</tbody></table>"]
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

  defp mark("line", {x, y, _, _}, _, tip),
    do: "<circle cx='#{x}' cy='#{y}' r='4'><title>#{tip}</title></circle>"

  defp mark("bar", {x, y, w, _}, zero, tip) when is_integer(y) and is_integer(zero),
    do:
      "<rect x='#{x}' y='#{min(y, zero)}' width='#{w}' height='#{abs(y - zero)}' rx='3'><title>#{tip}</title></rect>"

  defp filter_attr(_id, %{"filter_target" => target}), do: [" data-filter-target='", target, "'"]
  defp filter_attr("filter", _), do: " data-filter-target='*'"
  defp filter_attr(_, _), do: ""

  defp allowed?(set, action, object) do
    MapSet.member?(set, action) or MapSet.member?(set, "#{action}:#{object}")
  end

  defp attr(true, key), do: " " <> key
  defp attr(false, _), do: ""
end
