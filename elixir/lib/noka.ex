defmodule Noka do
  @moduledoc "Immutable per-session, per-view reducer."
  defstruct root: nil, rev: 0, last: nil, view: nil, local: %{}, live: %{}, retired: MapSet.new()
  @schema "E_SCHEMA"
  @limit "E_LIMIT"
  @id "E_ID"
  @rev "E_REV"
  @parent "E_PARENT"
  @containers ~w(stack grid tabs)
  @fields %{
    "init" => ~w(root),
    "append" => ~w(parent node),
    "set" => ~w(id props),
    "remove" => ~w(id),
    "snapshot" => ~w(root retired)
  }
  @doc "Apply up to 128 ordinary edits atomically. Recovery remains a separate host operation."
  def compose(s, [_ | _] = frames) when length(frames) <= 128 do
    Enum.reduce_while(frames, {:ok, s}, fn frame, {:ok, current} ->
      case reduce(current, frame) do
        {:ok, _} = next -> {:cont, next}
        error -> {:halt, error}
      end
    end)
  end

  def compose(_, _), do: {:error, @limit}

  def reduce(s, m, recovery \\ false)

  def reduce(s, m, recovery) when is_map(m) do
    ensure(m["v"] === 1, "E_VERSION")
    id(m["view"])
    ensure(is_integer(m["rev"]), @schema)
    keys(m, ~w(v view op rev) ++ (Map.get(@fields, m["op"]) || throw(@schema)))
    snapshot = m["op"] == "snapshot"
    ensure((not snapshot or recovery === true) and s.view in [nil, m["view"]], "E_DENIED")
    if s.last === m, do: {:ok, s}, else: commit(s, m, snapshot)
  catch
    code -> {:error, code}
  end

  def reduce(_, _, _), do: {:error, @schema}

  defp commit(s, m, snapshot) do
    rev = m["rev"]
    ensure(rev > s.rev and rev <= 9_007_199_254_740_991 and (snapshot or rev == s.rev + 1), @rev)
    root = change(s, m)
    live = scan(root, 1, "", %{})
    ensure(size(root) <= 4_194_304, @limit)
    retired = retire(s, live, m)
    ensure(map_size(live) + MapSet.size(retired) <= 8192, @limit)

    {:ok,
     %{
       s
       | root: root,
         rev: rev,
         last: m,
         view: m["view"],
         live: live,
         retired: retired,
         local: Map.take(s.local, Map.keys(live))
     }}
  end

  defp retire(s, live, m) do
    removed = Map.keys(s.live) -- Map.keys(live)
    required = Enum.reduce(removed, s.retired, &MapSet.put(&2, &1))

    retired =
      case m do
        %{"retired" => xs} when is_list(xs) ->
          ids = MapSet.new(xs, &id/1)
          ensure(MapSet.size(ids) == length(xs) and MapSet.subset?(required, ids), @id)
          ids

        %{"retired" => _} ->
          throw(@schema)

        _ ->
          required
      end

    Enum.each(live, fn {k, t} ->
      ensure(not MapSet.member?(retired, k) and Map.get(s.live, k, t) == t, @id)
    end)

    retired
  end

  defp change(_, %{"op" => "snapshot", "root" => r}), do: r
  defp change(%{rev: 0}, %{"op" => "init", "root" => r}), do: r
  defp change(%{rev: 0}, _), do: throw(@rev)
  defp change(_, %{"op" => "init"}), do: throw(@rev)

  defp change(s, m) do
    k = id(Map.get(m, "parent", m["id"]))
    ensure(Map.has_key?(s.live, k), @parent)
    ensure(m["op"] != "remove" or s.root["id"] != k, @parent)
    rewrite(s.root, k, m)
  end

  defp rewrite(%{"id" => k} = n, k, %{"op" => "set", "props" => p}) do
    ensure(is_map(p) and map_size(p) > 0 and Map.take(p, ~w(id type children)) == %{}, @schema)
    Map.merge(n, p)
  end

  defp rewrite(%{"id" => k, "children" => xs} = n, k, %{"op" => "append", "node" => child}),
    do: %{n | "children" => xs ++ [child]}

  defp rewrite(%{"id" => k}, k, %{"op" => "remove"}), do: nil
  defp rewrite(%{"id" => k}, k, _), do: throw(@parent)

  defp rewrite(%{"children" => xs} = n, k, m),
    do: %{n | "children" => Enum.map(xs, &rewrite(&1, k, m)) |> Enum.reject(&is_nil/1)}

  defp rewrite(n, _, _), do: n

  defp size(m) when is_map(m),
    do: Enum.reduce(m, 2, fn {k, v}, a -> a + byte_size(k) + 4 + size(v) end)

  defp size(xs) when is_list(xs), do: Enum.reduce(xs, 2, &(size(&1) + &2))
  defp size(x) when is_binary(x), do: byte_size(x) + 3
  defp size(_), do: 18

  defp scan(n, d, parent, acc) do
    ensure(d <= 32 and map_size(acc) < 2048, @limit)
    ensure(is_map(n), @schema)
    k = id(n["id"])
    ensure(not Map.has_key?(acc, k), @id)
    ensure(Map.get(n, "state", "ready") in ~w(ready loading error empty), @schema)
    fields = fields(n["type"], n)
    keys(Map.delete(n, "state"), ~w(id type) ++ fields)

    Enum.reduce(
      Map.get(n, "children", []),
      Map.put(acc, k, {n["type"], parent}),
      &scan(&1, d + 1, k, &2)
    )
  end

  defp fields(t, %{"children" => xs}) when t in @containers and is_list(xs), do: ["children"]
  defp fields(t, %{"label" => l} = n) when is_binary(l), do: props(t, n)
  defp fields(_, _), do: throw(@schema)
  defp props(t, _) when t in ~w(heading text button), do: ["label"]

  defp props("metric", %{"value" => v}) when is_integer(v) and abs(v) <= 9_007_199_254_740_991,
    do: ~w(label value)

  defp props("checkbox", %{"value" => v}) when is_boolean(v), do: ~w(label value)
  defp props("input", %{"value" => v}) when is_binary(v), do: ~w(label value)

  defp props(t, %{"items" => xs} = n) when is_list(xs) and t in ~w(select table diff evidence) do
    ensure(Enum.all?(xs, &is_binary/1), @schema)

    if t == "select" do
      ensure(n["value"] in xs, @schema)
      ~w(label items value)
    else
      ~w(label items)
    end
  end

  defp props(t, %{"items" => xs}) when t in ~w(line bar) and is_list(xs) do
    ensure(Enum.all?(xs, &(is_integer(&1) and abs(&1) <= 9_007_199_254_740_991)), @schema)
    ~w(label items)
  end

  defp props(_, _), do: throw(@schema)
  defp ensure(true, _), do: :ok
  defp ensure(false, code), do: throw(code)

  defp id(k) do
    ensure(is_binary(k), @schema)
    ensure(Regex.match?(~r/\A[a-z][a-z0-9_]{0,63}\z/, k), @id)
    k
  end

  defp keys(m, ks), do: ensure(Enum.sort(Map.keys(m)) == Enum.sort(ks), @schema)

  def interact(s, k, attrs) when is_map_key(s.live, k) and is_map(attrs) do
    local = Map.take(attrs, [:focus, :selection, :dirty, :filter, :expanded, :pending])
    %{s | local: Map.update(s.local, k, local, &Map.merge(&1, local))}
  end

  def interact(s, _, _), do: s

  def acknowledge(s, k, event) when is_binary(event) do
    if get_in(s.local, [k, :pending]) == event, do: reset(s, k), else: s
  end

  def reset(s, k) when is_map_key(s.local, k),
    do: %{s | local: Map.update!(s.local, k, &Map.drop(&1, [:dirty, :pending]))}

  def reset(s, _), do: s
end
