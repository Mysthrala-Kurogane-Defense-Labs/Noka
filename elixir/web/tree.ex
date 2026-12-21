defmodule Noka.Tree do
  @moduledoc "Live components for a validated Noka session."
  use Phoenix.Component

  def render(assigns) do
    ~H"""
    <section id={"n-" <> @node["id"]} class={@node["type"]}>
      <%= if Map.get(@node, "state", "ready") == "ready" do %>
        <.content node={@node} model={@model} query={@query} />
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
        <details id={"tab-" <> child["id"]} open={get_in(@model.local, [child["id"], :expanded])}>
          <summary>{child["id"]}</summary>
          <.render node={child} model={@model} query={@query} />
        </details>
      <% else %>
        <.render node={child} model={@model} query={@query} />
      <% end %>
    <% end %>
    """
  end

  defp content(assigns) do
    n = assigns.node
    id = n["id"]
    local = Map.get(assigns.model.local, id, %{})

    default =
      if id == "filter" and n["type"] == "input" and assigns.query != "",
        do: assigns.query,
        else: n["value"]

    assigns =
      assign(assigns,
        id: id,
        label: n["label"],
        value: Map.get(local, :dirty, default),
        items: n["items"]
      )

    ~H"""
    <%= case @node["type"] do %>
      <% "heading" -> %><h2>{@label}</h2>
      <% "text" -> %><p>{@label}</p>
      <% "button" -> %><button disabled>{@label}</button>
      <% "metric" -> %><strong>{@label}</strong> <output aria-live="polite">{@value}</output>
      <% "input" -> %><label>{@label} <input id={"field-" <> @id} name={@id} value={@value} /></label>
      <% "checkbox" -> %><label><input id={"field-" <> @id} name={@id} type="checkbox" checked={@value in [true,"true"]} />{@label}</label>
      <% "select" -> %>
        <label>{@label}<select id={"field-" <> @id} name={@id}>
          <option :if={@value not in @items} selected>{@value}</option>
          <option :for={item <- @items} selected={item == @value}>{item}</option>
        </select></label>
      <% "diff" -> %><h3>{@label}</h3><pre>{Enum.join(@items, "\n")}</pre>
      <% "evidence" -> %>
        <h3>{@label}</h3>
        <ul><li :for={item <- @items} :if={String.contains?(String.downcase(item), String.downcase(@query))}>{item}</li></ul>
      <% "table" -> %><.rows label={@label} items={@items} />
      <% kind when kind in ["line", "bar"] -> %>
        <figure>
          <% {zero, coords} = Noka.HTML.geometry(kind, @items) %>
          <svg aria-hidden="true" viewBox="0 0 500 200" fill="currentColor">
            <path d={"M5 #{zero}H495"} stroke="currentColor" opacity=".35" />
            <%= if kind == "line" do %>
              <polyline :if={coords != []} stroke="currentColor" stroke-width="3" stroke-linejoin="round" fill="none" points={Noka.HTML.points(coords)} />
              <circle :for={{x,y,_,value} <- coords} cx={x} cy={y} r="4"><title>{value}</title></circle>
            <% else %>
              <rect :for={{x,y,w,value} <- coords} x={x} y={min(zero,y)} width={w} height={abs(y-zero)} rx="3"><title>{value}</title></rect>
            <% end %>
          </svg>
          <.rows label={@label} items={@items} />
        </figure>
    <% end %>
    """
  end

  defp rows(assigns) do
    ~H"""
    <table><caption>{@label}</caption><tbody><tr :for={item <- @items}><td>{item}</td></tr></tbody></table>
    """
  end
end
