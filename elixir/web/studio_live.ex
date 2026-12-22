defmodule Noka.StudioLive do
  @moduledoc "Native Phoenix LiveView interactive studio backed by supervised Noka.Owner and Noka.Gate."
  use Phoenix.LiveView

  @actions %{
    "ack_alert" => true,
    "increment_metric" => false,
    "sample_reading" => false,
    "toggle_state" => false,
    "submit_request" => true
  }
  @allowed MapSet.new(Map.keys(@actions))

  def mount(_params, _session, socket) do
    {:ok,
     socket
     |> assign(
       owner: nil,
       binding: nil,
       template: "review",
       palette: "",
       density: "",
       confirmed: false,
       atomic: true,
       recovery: false,
       filter: "",
       add_parent: "root",
       add_type: "metric",
       add_label: "New component",
       target_node: "root",
       target_state: "ready",
       ndjson: "",
       seq: 0,
       last_event: nil,
       status: "Ready",
       audit: [],
       allowed_actions: @allowed,
       model: %Noka{}
     )
     |> load_template("review")}
  end

  def terminate(_reason, socket) do
    if is_pid(socket.assigns[:owner]) and Process.alive?(socket.assigns.owner) do
      Noka.Sessions.close(Noka.StudioSessions, socket.assigns.owner)
    end

    :ok
  end

  def handle_event("select_template", %{"template" => tpl}, socket) do
    {:noreply, load_template(socket, tpl)}
  end

  def handle_event("host_style", params, socket) do
    palette =
      if params["palette"] in ["", "jade", "ember"],
        do: params["palette"],
        else: socket.assigns.palette

    density =
      if params["density"] in ["", "compact"], do: params["density"], else: socket.assigns.density

    confirmed = params["confirmed"] in ["true", "on"]
    {:noreply, assign(socket, palette: palette, density: density, confirmed: confirmed)}
  end

  def handle_event("form_change", %{"_target" => [id]} = params, socket) do
    model = socket.assigns.model
    val = params[id]

    next =
      case model.live[id] do
        {"checkbox", _} ->
          Noka.interact(model, id, %{dirty: val == "on"})

        {type, _}
        when type in ["input", "select"] and is_binary(val) and byte_size(val) <= 1024 ->
          Noka.interact(model, id, %{dirty: val})

        _ ->
          model
      end

    filter =
      if is_binary(params["filter"]) and byte_size(params["filter"]) <= 1024,
        do: params["filter"],
        else: socket.assigns.filter

    {:noreply, assign(socket, model: next, filter: filter)}
  end

  def handle_event("form_change", _, socket), do: {:noreply, socket}

  def handle_event("compose_change", params, socket) do
    {:noreply,
     assign(socket,
       add_parent: params["parent"] || socket.assigns.add_parent,
       add_type: params["type"] || socket.assigns.add_type,
       add_label: params["label"] || socket.assigns.add_label,
       target_node: params["target"] || socket.assigns.target_node,
       target_state: params["state"] || socket.assigns.target_state,
       ndjson: params["ndjson"] || socket.assigns.ndjson,
       atomic: params["atomic"] in ["true", "on", true],
       recovery: params["recovery"] in ["true", "on", true]
     )}
  end

  def handle_event("append_node", _params, socket) do
    seq = socket.assigns.seq + 1
    model = socket.assigns.model

    label =
      if String.trim(socket.assigns.add_label) == "",
        do: "Component",
        else: String.trim(socket.assigns.add_label)

    frame = %{
      "v" => 1,
      "view" => "studio",
      "rev" => model.rev + 1,
      "op" => "append",
      "parent" => socket.assigns.add_parent,
      "node" => sample_node(socket.assigns.add_type, label, seq, model)
    }

    {:noreply, socket |> assign(seq: seq) |> apply_frame(frame, false)}
  end

  def handle_event("set_state", _params, socket) do
    model = socket.assigns.model

    frame = %{
      "v" => 1,
      "view" => "studio",
      "rev" => model.rev + 1,
      "op" => "set",
      "id" => socket.assigns.target_node,
      "props" => %{"state" => socket.assigns.target_state}
    }

    {:noreply, apply_frame(socket, frame, false)}
  end

  def handle_event("remove_node", _params, socket) do
    model = socket.assigns.model

    frame = %{
      "v" => 1,
      "view" => "studio",
      "rev" => model.rev + 1,
      "op" => "remove",
      "id" => socket.assigns.target_node
    }

    {:noreply, apply_frame(socket, frame, false)}
  end

  def handle_event("send_ndjson", _params, socket) do
    raw = socket.assigns.ndjson
    text = if String.ends_with?(raw, "\n"), do: raw, else: raw <> "\n"

    {wire, decoded} =
      Noka.Wire.feed(%Noka.Wire{}, text, [], fn item, acc -> [item | acc] end)

    {:noreply, commit_ndjson(socket, Noka.Wire.finish(wire), Enum.reverse(decoded))}
  end

  def handle_event("test_gap", _params, socket) do
    model = socket.assigns.model

    frame = %{
      "v" => 1,
      "view" => "studio",
      "rev" => model.rev + 5,
      "op" => "set",
      "id" => model.root["id"],
      "props" => %{"state" => "ready"}
    }

    {:noreply, apply_frame(socket, frame, false)}
  end

  def handle_event("recover_snapshot", _params, socket) do
    model = socket.assigns.model

    frame = %{
      "v" => 1,
      "view" => "studio",
      "rev" => model.rev + 5,
      "op" => "snapshot",
      "root" => model.root,
      "retired" => model.retired |> MapSet.to_list() |> Enum.sort()
    }

    {:noreply, apply_frame(socket, frame, true)}
  end

  def handle_event("noka_action", %{"action" => action, "object" => object}, socket) do
    seq = socket.assigns.seq + 1
    input = collect_inputs(socket.assigns.model)

    payload = %{
      id: "ev_#{seq}",
      action: action,
      object: object,
      rev: socket.assigns.model.rev,
      input: input
    }

    {:noreply, socket |> assign(seq: seq, last_event: payload) |> dispatch_event(payload)}
  end

  def handle_event("replay_event", _params, socket) do
    case socket.assigns.last_event do
      nil -> {:noreply, socket}
      payload -> {:noreply, dispatch_event(socket, payload)}
    end
  end

  def handle_event(_, _, socket), do: {:noreply, socket}

  defp commit_ndjson(socket, {:error, code}, _frames),
    do: record_audit(socket, "frame", code, "Incomplete NDJSON stream")

  defp commit_ndjson(socket, :ok, frames) do
    if socket.assigns.atomic do
      apply_atomic(socket, frames)
    else
      apply_sequential(socket, frames)
    end
  end

  defp apply_sequential(socket, frames) do
    Enum.reduce(frames, socket, fn
      {:ok, m}, acc -> apply_frame(acc, m, acc.assigns.recovery)
      {:error, code}, acc -> record_audit(acc, "frame", code, "Rejected frame")
    end)
  end

  defp apply_atomic(socket, frames) do
    case Enum.find(frames, &match?({:error, _}, &1)) do
      {:error, code} ->
        record_audit(socket, "frame", code, "Atomic batch rejected during decode")

      nil ->
        decoded = Enum.map(frames, &elem(&1, 1))

        case Noka.compose(socket.assigns.model, decoded) do
          {:ok, _} ->
            Enum.reduce(decoded, socket, &apply_frame(&2, &1, false))

          {:error, code} ->
            record_audit(socket, "frame", code, "Atomic compose rolled back")
        end
    end
  end

  defp apply_frame(socket, frame, recovery) do
    case GenServer.call(socket.assigns.owner, {socket.assigns.binding, {:frame, frame, recovery}}) do
      {:ok, rev} ->
        {:ok, next} = Noka.reduce(socket.assigns.model, frame, recovery)
        sync_model(socket, next, "frame", "ok", "Committed #{frame["op"]} rev #{rev}")

      {:error, code} ->
        record_audit(socket, "frame", code, "Rejected #{frame["op"]}")
    end
  end

  defp dispatch_event(socket, %{id: id, action: action, object: object, rev: rev, input: input}) do
    binding = socket.assigns.binding

    scope =
      Map.merge(binding, %{
        "action" => action,
        "object" => object,
        "permission" => "studio_synthetic"
      })

    grant =
      case Map.fetch(@actions, action) do
        {:ok, sensitive} ->
          %{scope: scope, sensitive: sensitive, validate: &(byte_size(&1) <= 256)}

        :error ->
          nil
      end

    event = %{"scope" => scope, "id" => id, "rev" => rev, "input" => input}

    case GenServer.call(
           socket.assigns.owner,
           {binding, {:event, grant, event, socket.assigns.confirmed}}
         ) do
      :dispatch ->
        case mutation_frame(socket.assigns.model, action, object, input) do
          nil ->
            record_audit(socket, "event", "dispatch", "Dispatched #{action} on #{object}")

          frame ->
            apply_frame(socket, frame, false)
            |> record_audit("event", "dispatch", "action=#{action} object=#{object}")
        end

      :retry ->
        record_audit(socket, "event", "retry", "Deduplicated event id=#{id}")

      {:error, code} ->
        record_audit(
          socket,
          "event",
          code,
          "Rejected action=#{action} confirmed=#{socket.assigns.confirmed}"
        )
    end
  end

  defp load_template(socket, tpl) do
    if is_pid(socket.assigns[:owner]) and Process.alive?(socket.assigns.owner) do
      Noka.Sessions.close(Noka.StudioSessions, socket.assigns.owner)
    end

    sid = "ex_#{System.unique_integer([:positive])}"

    binding = %{
      "principal" => "studio_operator",
      "tenant" => "synthetic",
      "session" => sid,
      "view" => "studio"
    }

    {:ok, owner} = Noka.Sessions.open(Noka.StudioSessions, binding: binding, idle: 1_800_000)
    {:ok, init} = Noka.Wire.decode(template_json(tpl))
    {:ok, _} = GenServer.call(owner, {binding, {:frame, init, false}})
    {:ok, model} = Noka.reduce(%Noka{}, init)

    sample =
      JSON.encode!(%{
        v: 1,
        view: "studio",
        rev: 2,
        op: "append",
        parent: model.root["id"],
        node: %{id: "custom_note", type: "text", label: "Streamed incremental note"}
      })

    socket
    |> assign(
      owner: owner,
      binding: binding,
      template: tpl,
      filter: "",
      last_event: nil,
      ndjson: sample
    )
    |> sync_model(model, "session", "ok", "Opened template '#{tpl}'")
  end

  defp sync_model(socket, model, kind, code, detail) do
    live = model.live |> Map.keys() |> Enum.sort()
    containers = containers(model.root)

    parent =
      if socket.assigns.add_parent in containers,
        do: socket.assigns.add_parent,
        else: hd(containers)

    non_root = Enum.reject(live, &(&1 == model.root["id"]))

    target =
      if socket.assigns.target_node in live,
        do: socket.assigns.target_node,
        else: List.first(non_root) || model.root["id"]

    socket
    |> assign(model: model, add_parent: parent, target_node: target)
    |> record_audit(kind, code, detail)
  end

  defp record_audit(socket, kind, code, detail) do
    seq = socket.assigns.seq + 1
    entry = "##{seq} [#{kind}:#{code}] rev #{socket.assigns.model.rev} — #{detail}"
    audit = Enum.take([entry | socket.assigns.audit], 24)

    assign(socket,
      seq: seq,
      audit: audit,
      status: "Result: #{code} (rev #{socket.assigns.model.rev})"
    )
  end

  defp containers(%{"id" => id, "type" => t, "children" => xs})
       when t in ["stack", "grid", "tabs"],
       do: [id | Enum.flat_map(xs, &containers/1)]

  defp containers(_), do: []

  defp collect_inputs(model) do
    model.local
    |> Enum.map(fn {k, v} -> if Map.has_key?(v, :dirty), do: "#{k}=#{v.dirty}" end)
    |> Enum.reject(&is_nil/1)
    |> Enum.join(" · ")
  end

  defp find_node(%{"id" => id} = n, id), do: n
  defp find_node(%{"children" => xs}, id), do: Enum.find_value(xs, &find_node(&1, id))
  defp find_node(_, _), do: nil

  defp mutation_frame(model, action, object, input) do
    target = find_node(model.root, object)
    next_rev = model.rev + 1

    case mutate_props(action, target, next_rev, input) do
      nil ->
        nil

      props ->
        %{
          "v" => 1,
          "view" => "studio",
          "rev" => next_rev,
          "op" => "set",
          "id" => object,
          "props" => props
        }
    end
  end

  defp mutate_props("ack_alert", %{"type" => "metric", "value" => v}, _, _),
    do: %{"value" => max(0, v - 1)}

  defp mutate_props("increment_metric", %{"type" => "metric", "value" => v}, _, _),
    do: %{"value" => v + 1}

  defp mutate_props("sample_reading", %{"type" => t, "items" => xs} = target, next_rev, _)
       when t in ["line", "bar"] do
    last = List.last(xs) || 40
    delta = if rem(next_rev, 2) == 0, do: 5, else: -3
    items = Enum.take(xs ++ [min(999, max(0, last + delta))], -12)
    with_labels(items, target["labels"], next_rev)
  end

  defp mutate_props("toggle_state", %{} = target, _, _) do
    next_state = if Map.get(target, "state", "ready") == "ready", do: "loading", else: "ready"
    %{"state" => next_state}
  end

  defp mutate_props("submit_request", %{"type" => "table"} = target, next_rev, input) do
    summary = clean_summary(input)
    append_table_row(target, next_rev, summary)
  end

  defp mutate_props(_, _, _, _), do: nil

  defp with_labels(items, labels, next_rev) when is_list(labels),
    do: %{"items" => items, "labels" => Enum.take(labels ++ ["R#{next_rev}"], -12)}

  defp with_labels(items, _, _), do: %{"items" => items}

  defp clean_summary(input) do
    trimmed = String.trim(input)
    if trimmed == "", do: "Synthetic request approved", else: String.slice(trimmed, 0, 64)
  end

  defp append_table_row(%{"rows" => rows}, next_rev, summary),
    do: %{"rows" => rows ++ [["REV-#{next_rev}", summary, "Verified"]]}

  defp append_table_row(%{"items" => items}, _, summary),
    do: %{"items" => items ++ [summary]}

  defp sample_node(type, label, seq, model) do
    id = "#{type}_#{seq}"

    Map.merge(
      %{"id" => id, "type" => type, "label" => label},
      node_defaults(type, id, seq, model)
    )
  end

  defp node_defaults(t, _, seq, _) when t in ["stack", "grid", "tabs"],
    do: %{"children" => [%{"id" => "item_#{seq}", "type" => "text", "label" => "Child item"}]}

  defp node_defaults("metric", _, _, _), do: %{"value" => 42, "unit" => "units"}
  defp node_defaults("input", _, _, _), do: %{"value" => "", "placeholder" => "Enter value"}
  defp node_defaults("checkbox", _, _, _), do: %{"value" => false}

  defp node_defaults("select", _, _, _),
    do: %{"items" => ["Alpha", "Beta", "Gamma"], "value" => "Alpha"}

  defp node_defaults("button", id, _, model) do
    target = model.live |> Map.keys() |> Enum.find(id, &(&1 != model.root["id"]))
    %{"action" => "increment_metric", "object" => target}
  end

  defp node_defaults("table", _, _, _),
    do: %{
      "columns" => ["Asset", "Reading", "State"],
      "rows" => [["Unit 1", "98%", "OK"], ["Unit 2", "74%", "Check"]]
    }

  defp node_defaults(t, _, _, _) when t in ["line", "bar"],
    do: %{"unit" => "kPa", "labels" => ["T1", "T2", "T3", "T4"], "items" => [12, 28, 21, 35]}

  defp node_defaults("diff", _, _, _), do: %{"items" => ["- old: 10", "+ new: 14"]}

  defp node_defaults("evidence", _, _, _),
    do: %{"items" => ["EV-10 · Pump D · nominal", "EV-11 · Valve E · checked"]}

  defp node_defaults(_, _, _, _), do: %{}

  defp template_json("ops") do
    ~S|{"v":1,"view":"studio","rev":1,"op":"init","root":{"id":"root","type":"stack","label":"Operations dashboard","children":[{"id":"head","type":"heading","label":"Substation 04 · Live Operations"},{"id":"sub","type":"text","label":"Interactive Noka session backed by OTP Noka.Owner, real Gate events and LiveView diffs."},{"id":"kpis","type":"grid","label":"Key indicators","children":[{"id":"load","type":"metric","label":"Active load","value":84,"unit":"MW"},{"id":"alerts","type":"metric","label":"Open alerts","value":3,"unit":"items"},{"id":"uptime","type":"metric","label":"Availability","value":99,"unit":"%"}]},{"id":"controls","type":"grid","label":"Host actions","children":[{"id":"btn_sample","type":"button","label":"Sample live reading","action":"sample_reading","object":"trend"},{"id":"btn_inc","type":"button","label":"Increment load (+1)","action":"increment_metric","object":"load"},{"id":"btn_ack","type":"button","label":"Acknowledge alert (sensitive)","action":"ack_alert","object":"alerts"}]},{"id":"trend","type":"bar","label":"Hourly load","unit":"MW","labels":["06h","07h","08h","09h","10h","11h"],"items":[62,71,78,81,79,84]},{"id":"filter","type":"input","label":"Filter telemetry","value":"","placeholder":"Search unit or status","filter_target":"telemetry"},{"id":"telemetry","type":"table","label":"Feeder telemetry","columns":["Feeder","Load","Voltage","State"],"rows":[["FD-01","28 MW","13.8 kV","Nominal"],["FD-02","31 MW","13.7 kV","Warning"],["FD-03","25 MW","13.8 kV","Nominal"]]}]}}|
  end

  defp template_json("workflow") do
    ~S|{"v":1,"view":"studio","rev":1,"op":"init","root":{"id":"root","type":"stack","label":"Approval workflow","children":[{"id":"head","type":"heading","label":"Maintenance Access Request"},{"id":"sub","type":"text","label":"Sensitive actions require explicit confirmation and one-time event IDs enforced by Noka.Gate."},{"id":"form_grid","type":"grid","label":"Request details","children":[{"id":"operator","type":"input","label":"Operator name","value":"","placeholder":"Enter operator name"},{"id":"zone","type":"select","label":"Target zone","items":["Zone A · Turbine","Zone B · Cooling","Zone C · Switchgear"],"value":"Zone A · Turbine"},{"id":"safety","type":"checkbox","label":"Lockout checklist verified","value":false}]},{"id":"actions","type":"grid","label":"Actions","children":[{"id":"btn_submit","type":"button","label":"Record synthetic approval (sensitive)","action":"submit_request","object":"log_table"},{"id":"btn_toggle","type":"button","label":"Toggle log loading state","action":"toggle_state","object":"log_table"}]},{"id":"log_table","type":"table","label":"Recorded approvals","columns":["Event","Summary","Result"],"rows":[["INIT","Synthetic session opened","Ready"]]},{"id":"diff_box","type":"diff","label":"Proposed policy change","items":["- mode: passive_observation","+ mode: verified_maintenance_window"]}]}}|
  end

  defp template_json("catalogue") do
    ~S|{"v":1,"view":"studio","rev":1,"op":"init","root":{"id":"root","type":"stack","label":"Full 15-component catalogue","children":[{"id":"head","type":"heading","label":"Complete Protocol 1 Catalogue"},{"id":"intro","type":"text","label":"All 15 component types rendered natively by Noka with zero third-party browser dependencies."},{"id":"tabs","type":"tabs","label":"Component groups","children":[{"id":"tab_metrics","type":"grid","label":"Metrics & Charts","children":[{"id":"m_one","type":"metric","label":"Throughput","value":1240,"unit":"ops/s"},{"id":"m_two","type":"metric","label":"Error rate","value":0,"unit":"ppm"},{"id":"c_line","type":"line","label":"Latency trend","unit":"us","labels":["P1","P2","P3","P4"],"items":[14,19,16,12]},{"id":"c_bar","type":"bar","label":"Signed delta","unit":"dB","labels":["A","B","C","D"],"items":[-8,0,6,11]}]},{"id":"tab_inputs","type":"grid","label":"Inputs & Controls","children":[{"id":"f_input","type":"input","label":"Search filter","value":"","placeholder":"Type to filter evidence","filter_target":"ev_list"},{"id":"f_select","type":"select","label":"Priority","items":["Low","Normal","High"],"value":"Normal"},{"id":"f_check","type":"checkbox","label":"Retain draft across updates","value":true},{"id":"f_btn","type":"button","label":"Authorized action","action":"increment_metric","object":"m_one"},{"id":"f_disabled","type":"button","label":"Unbound button (denied by default)"}]},{"id":"tab_data","type":"stack","label":"Tables, Diff & Evidence","children":[{"id":"tbl","type":"table","label":"Multi-column table","columns":["Component","Status","A11y"],"rows":[["table","Ready","Caption + scope=col"],["line / bar","Ready","SVG + data table"],["tabs","Ready","Native disclosure"]]},{"id":"df","type":"diff","label":"Protocol diff","items":["- rev 1: pending=3","+ rev 2: pending=2"]},{"id":"ev_list","type":"evidence","label":"Evidence list","items":["EV-01 · Pump A · nominal","EV-02 · Valve B · reviewed","EV-03 · Sensor C · calibrated"]}]}]}]}}|
  end

  defp template_json(_) do
    ~S|{"v":1,"view":"studio","rev":1,"op":"init","root":{"id":"root","type":"stack","label":"OT evidence review","children":[{"id":"title","type":"heading","label":"Station 07 · Evidence review"},{"id":"kpis","type":"grid","label":"Station summary","children":[{"id":"count","type":"metric","label":"Pending review","value":3,"unit":"items"},{"id":"pressure","type":"metric","label":"Mean pressure","value":43,"unit":"kPa"},{"id":"sensors","type":"metric","label":"Active sensors","value":4,"unit":"online"}]},{"id":"filter","type":"input","label":"Filter evidence","value":"","placeholder":"Search records (e.g. pump, valve)","filter_target":"records"},{"id":"records","type":"evidence","label":"Source records","items":["EV-01 · Pump A · bearing vibration 4.2 mm/s","EV-02 · Valve B · stem travel 68%","EV-03 · Pump C · discharge pressure 53 kPa"]},{"id":"trend","type":"line","label":"Line pressure trend","unit":"kPa","labels":["08:00","08:15","08:30","08:45","09:00"],"items":[32,45,39,48,53]},{"id":"telemetry","type":"table","label":"Traceable source telemetry","columns":["Record","Asset","Reading","Status"],"rows":[["EV-01","Pump A","4.2 mm/s","Open"],["EV-02","Valve B","68% travel","In review"],["EV-03","Pump C","53 kPa","Open"]]},{"id":"actions","type":"grid","label":"Review actions","children":[{"id":"btn_ack","type":"button","label":"Acknowledge EV-02 (sensitive)","action":"ack_alert","object":"count"},{"id":"btn_sample","type":"button","label":"Add pressure sample","action":"sample_reading","object":"trend"}]}]}}|
  end

  def render(assigns) do
    assigns =
      assign(assigns,
        containers: containers(assigns.model.root),
        live_list: assigns.model.live |> Map.keys() |> Enum.sort(),
        retired_list: assigns.model.retired |> MapSet.to_list() |> Enum.sort()
      )

    ~H"""
    <main class="studio-shell" data-rev={@model.rev} data-live={Enum.join(@live_list, " ")}>
      <header class="page-head">
        <h1>Noka · Interactive Studio</h1>
        <nav class="top-nav" aria-label="Views">
          <a href="/">OT Review</a>
          <a href="/studio" aria-current="page">Interactive Studio</a>
        </nav>
      </header>

      <section class="studio-toolbar" aria-label="Workspace controls">
        <form phx-change="select_template" class="tool-group">
          <label>Template
            <select name="template">
              <option value="review" selected={@template == "review"}>Station 07 · OT Evidence Review</option>
              <option value="ops" selected={@template == "ops"}>Substation 04 · Operations Dashboard</option>
              <option value="workflow" selected={@template == "workflow"}>Maintenance Approval Workflow</option>
              <option value="catalogue" selected={@template == "catalogue"}>Full 15-Component Catalogue</option>
            </select>
          </label>
        </form>
        <form phx-change="host_style" class="tool-group">
          <label>Host palette
            <select name="palette">
              <option value="" selected={@palette == ""}>Default (Iris)</option>
              <option value="jade" selected={@palette == "jade"}>Jade</option>
              <option value="ember" selected={@palette == "ember"}>Ember</option>
            </select>
          </label>
          <label>Density
            <select name="density">
              <option value="" selected={@density == ""}>Normal</option>
              <option value="compact" selected={@density == "compact"}>Compact</option>
            </select>
          </label>
          <label class="inline-check">
            <input name="confirmed" type="checkbox" checked={@confirmed} /> Confirm sensitive actions
          </label>
        </form>
        <div class="tool-meta">
          <span id="studio-status" role="status">{@status}</span>
          <button type="button" phx-click="replay_event" disabled={is_nil(@last_event)}>Replay last event ID</button>
          <button type="button" phx-click="test_gap">Test revision gap</button>
          <button type="button" phx-click="recover_snapshot">Authenticated snapshot</button>
        </div>
      </section>

      <div class="studio-layout">
        <div class="studio-stage-wrap">
          <div class="stage-bar">
            <strong>Live Noka View</strong>
            <span id="stage-rev">view studio · rev {@model.rev}</span>
          </div>
          <div id="stage" class="studio-stage" data-palette={if @palette != "", do: @palette} data-density={if @density != "", do: @density}>
            <form phx-change="form_change" id="studio-live-form">
              <Noka.Tree.render node={@model.root} model={@model} query={@filter} allowed_actions={@allowed_actions} />
            </form>
          </div>
        </div>

        <aside class="studio-inspector" aria-label="Protocol inspector">
          <form phx-change="compose_change" class="panel-card">
            <h2>Compose Frame</h2>
            <div class="compose-grid">
              <label>Parent container
                <select name="parent">
                  <option :for={c <- @containers} value={c} selected={c == @add_parent}>{c}</option>
                </select>
              </label>
              <label>Component type
                <select name="type">
                  <option :for={t <- ~w(metric heading text input select checkbox button table line bar diff evidence grid stack tabs)} value={t} selected={t == @add_type}>{t}</option>
                </select>
              </label>
              <label>Label
                <input name="label" value={@add_label} />
              </label>
            </div>
            <div class="btn-row">
              <button type="button" phx-click="append_node">Append node</button>
            </div>

            <h2>Node Lifecycle</h2>
            <div class="compose-grid">
              <label>Target live node
                <select name="target">
                  <option :for={id <- @live_list} value={id} selected={id == @target_node}>{id}</option>
                </select>
              </label>
              <label>State
                <select name="state">
                  <option :for={st <- ~w(ready loading empty error)} value={st} selected={st == @target_state}>{st}</option>
                </select>
              </label>
            </div>
            <div class="btn-row">
              <button type="button" phx-click="set_state">Apply state</button>
              <button type="button" phx-click="remove_node">Remove &amp; retire ID</button>
            </div>

            <h2>Raw NDJSON</h2>
            <label>Frames (one JSON object per line)
              <textarea name="ndjson" rows="5" spellcheck="false">{@ndjson}</textarea>
            </label>
            <div class="btn-row">
              <label class="inline-check"><input name="atomic" type="checkbox" checked={@atomic} /> Atomic compose</label>
              <label class="inline-check"><input name="recovery" type="checkbox" checked={@recovery} /> Recovery</label>
              <button type="button" phx-click="send_ndjson">Send NDJSON</button>
            </div>
          </form>

          <section class="panel-card">
            <h2>Audit &amp; Retired IDs</h2>
            <p class="small-meta">Retired IDs: <code>{if @retired_list == [], do: "none", else: Enum.join(@retired_list, ", ")}</code></p>
            <ul id="audit-log" class="audit-list" tabindex="0" aria-label="Audit log">
              <li :for={entry <- @audit}>{entry}</li>
            </ul>
          </section>
        </aside>
      </div>
    </main>
    """
  end
end
