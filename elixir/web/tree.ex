defmodule Noka.Tree do
  @moduledoc "Live HEEx components for a validated Noka session."
  use Phoenix.Component

  def render(assigns) do
    assigns =
      assigns
      |> Map.put_new(:allowed_actions, MapSet.new())
      |> Map.put_new_lazy(:filters, fn ->
        Noka.HTML.collect_filters(assigns.model.root, assigns.model, assigns.query)
      end)

    ~H"""
    <section
      id={"n-" <> @node["id"]}
      class={@node["type"]}
      aria-label={if @node["type"] in ["stack", "grid", "tabs"] and is_binary(@node["label"]) and @node["label"] != "", do: @node["label"]}
    >
      <%= if Map.get(@node, "state", "ready") == "ready" do %>
        <.content node={@node} model={@model} query={@query} allowed_actions={@allowed_actions} filters={@filters} />
      <% else %>
        <p role="status">{@node["state"]}</p>
      <% end %>
    </section>
    """
  end

  defp content(%{node: %{"children" => _}} = assigns) do
    ~H"""
    <%= for child <- @node["children"] do %>
      <%= if @node["type"] == "tabs" do %>
        <details id={"tab-" <> child["id"]} open={tab_open?(@model, @node["id"], child["id"])}>
          <summary>{if is_binary(child["label"]) and child["label"] != "", do: child["label"], else: child["id"]}</summary>
          <.render node={child} model={@model} query={@query} allowed_actions={@allowed_actions} filters={@filters} />
        </details>
      <% else %>
        <.render node={child} model={@model} query={@query} allowed_actions={@allowed_actions} filters={@filters} />
      <% end %>
    <% end %>
    """
  end

  defp content(assigns) do
    assigns = prepare_leaf(assigns)

    ~H"""
    <%= case @node["type"] do %>
      <% "heading" -> %><h2>{@label}</h2>
      <% "text" -> %><p>{@label}</p>
      <% "button" -> %>
        <%= if @btn_allowed do %>
          <button type="button" phx-click="noka_action" phx-value-action={@action} phx-value-object={@object} phx-value-node={@id} data-noka-action={@action} data-noka-object={@object} data-noka-node={@id}>{@label}</button>
        <% else %>
          <button type="button" disabled data-noka-action={@action} data-noka-object={if @action, do: @object} data-noka-node={if @action, do: @id}>{@label}</button>
        <% end %>
      <% "metric" -> %>
        <strong>{@label}</strong>
        <div class="metric-value">
          <output aria-live="polite">{@value}</output>
          <span :if={is_binary(@unit) and @unit != ""} class="metric-unit">{@unit}</span>
        </div>
      <% "input" -> %>
        <label>{@label} <input id={"field-" <> @id} name={@id} value={@value} placeholder={@placeholder} data-filter-target={@filter_target} /></label>
      <% "checkbox" -> %>
        <label><input id={"field-" <> @id} name={@id} type="checkbox" checked={@value in [true, "true"]} />{@label}</label>
      <% "select" -> %>
        <label>{@label}<select id={"field-" <> @id} name={@id} data-filter-target={@filter_target}>
          <option :if={@value not in @items} selected>{@value}</option>
          <option :for={item <- @items} selected={item == @value}>{item}</option>
        </select></label>
      <% "diff" -> %><h3>{@label}</h3><pre>{Enum.join(@items, "\n")}</pre>
      <% "evidence" -> %>
        <h3>{@label}</h3>
        <ul><li :for={item <- @items} hidden={@needle != "" and not String.contains?(String.downcase(item), @needle)}>{item}</li></ul>
      <% "table" -> %>
        <%= if is_list(@columns) do %>
          <div class="table-scroll">
            <table>
              <caption>{@label}</caption>
              <thead><tr><th :for={col <- @columns} scope="col">{col}</th></tr></thead>
              <tbody>
                <tr :for={row <- @rows} hidden={@needle != "" and not Enum.any?(row, &String.contains?(String.downcase(&1), @needle))}>
                  <td :for={cell <- row}>{cell}</td>
                </tr>
              </tbody>
            </table>
          </div>
        <% else %>
          <.rows label={@label} items={@items} needle={@needle} />
        <% end %>
      <% kind when kind in ["line", "bar"] -> %>
        <figure>
          <% {zero, coords} = Noka.HTML.geometry(kind, @items) %>
          <% unit_suffix = if is_binary(@unit) and @unit != "", do: " " <> @unit, else: "" %>
          <svg aria-hidden="true" viewBox="0 0 500 200" fill="currentColor">
            <path d={"M5 #{zero}H495"} stroke="currentColor" opacity=".35" />
            <%= if kind == "line" do %>
              <polyline :if={coords != []} stroke="currentColor" stroke-width="3" stroke-linejoin="round" fill="none" points={Noka.HTML.points(coords)} />
              <circle :for={{{x, y, _, value}, idx} <- Enum.with_index(coords)} cx={x} cy={y} r="4">
                <title>{chart_tip(@labels, idx, value, unit_suffix)}</title>
              </circle>
            <% else %>
              <rect :for={{{x, y, w, value}, idx} <- Enum.with_index(coords)} x={x} y={min(zero, y)} width={w} height={abs(y - zero)} rx="3">
                <title>{chart_tip(@labels, idx, value, unit_suffix)}</title>
              </rect>
            <% end %>
          </svg>
          <div :if={is_list(@labels) and @labels != []} class="chart-axis" aria-hidden="true">
            <span :for={lbl <- @labels}>{lbl}</span>
          </div>
          <.chart_table label={@label} unit={@unit} labels={@labels} items={@items} />
        </figure>
    <% end %>
    """
  end

  defp chart_tip(labels, idx, value, unit_suffix) when is_list(labels) do
    case Enum.at(labels, idx) do
      nil -> "#{value}#{unit_suffix}"
      lbl -> "#{lbl}: #{value}#{unit_suffix}"
    end
  end

  defp chart_tip(_, _, value, unit_suffix), do: "#{value}#{unit_suffix}"

  defp chart_table(assigns) do
    ~H"""
    <%= if is_list(@labels) do %>
      <table>
        <caption>{if is_binary(@unit) and @unit != "", do: "#{@label} (#{@unit})", else: @label}</caption>
        <thead><tr><th scope="col">Point</th><th scope="col">{if is_binary(@unit) and @unit != "", do: "Value (#{@unit})", else: "Value"}</th></tr></thead>
        <tbody>
          <tr :for={{lbl, val} <- Enum.zip(@labels, @items)}><th scope="row">{lbl}</th><td>{val}</td></tr>
        </tbody>
      </table>
    <% else %>
      <.rows label={if is_binary(@unit) and @unit != "", do: "#{@label} (#{@unit})", else: @label} items={@items} needle="" />
    <% end %>
    """
  end

  defp rows(assigns) do
    ~H"""
    <table><caption>{@label}</caption><tbody>
      <tr :for={item <- @items} hidden={@needle != "" and not String.contains?(String.downcase(to_string(item)), @needle)}><td>{item}</td></tr>
    </tbody></table>
    """
  end

  defp tab_open?(model, tabs_id, child_id) do
    case get_in(model.local, [tabs_id, :expanded]) do
      %MapSet{} = set -> MapSet.member?(set, child_id)
      _ -> get_in(model.local, [child_id, :expanded]) == true
    end
  end

  defp prepare_leaf(assigns) do
    n = assigns.node
    id = n["id"]
    local = Map.get(assigns.model.local, id, %{})
    action = n["action"]
    object = n["object"] || id

    assign(assigns,
      id: id,
      label: n["label"],
      unit: n["unit"],
      placeholder: n["placeholder"],
      filter_target: n["filter_target"] || default_target(id),
      value: Map.get(local, :dirty, leaf_default(n, assigns.query)),
      items: n["items"],
      labels: n["labels"],
      columns: n["columns"],
      rows: n["rows"],
      needle: leaf_needle(assigns.filters, id, assigns.query),
      action: action,
      object: object,
      btn_allowed: action_allowed?(assigns.allowed_actions, action, object)
    )
  end

  defp default_target("filter"), do: "*"
  defp default_target(_), do: nil

  defp leaf_default(%{"id" => "filter", "type" => "input"}, q) when q != "", do: q
  defp leaf_default(n, _), do: n["value"]

  defp leaf_needle(filters, id, query) do
    Map.get(filters, id) || Map.get(filters, "*") || String.downcase(query)
  end

  defp action_allowed?(allowed, action, object) when is_binary(action) do
    MapSet.member?(allowed, action) or MapSet.member?(allowed, "#{action}:#{object}")
  end

  defp action_allowed?(_, _, _), do: false
end
