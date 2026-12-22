defmodule Noka.ContractTest do
  use ExUnit.Case, async: true
  alias Noka.{Gate, HTML, Owner, Wire}

  @binding %{"session" => "s", "tenant" => "t", "view" => "review", "principal" => "u"}

  test "retained controls, disclosure and matching acknowledgement" do
    {:ok, s} = Noka.reduce(%Noka{}, JSON.decode!(File.read!("../fixtures/catalogue.ndjson")))

    edited =
      s
      |> Noka.interact("tabs", %{expanded: MapSet.new(["select"])})
      |> Noka.interact("select", %{dirty: "<draft>", pending: "once"})

    html = edited |> Noka.acknowledge("select", "wrong") |> HTML.render("")
    assert html =~ "<details id='tab-select' open><summary>&lt;unsafe&gt; &amp; ノカ"
    assert html =~ "<option selected>&lt;draft&gt;</option>"
    refute HTML.render(Noka.acknowledge(edited, "select", "once"), "") =~ "&lt;draft&gt;"

    assert {:ok, removed} =
             Noka.reduce(edited, %{
               "v" => 1,
               "view" => "catalogue",
               "rev" => 2,
               "op" => "remove",
               "id" => "select"
             })

    refute Map.has_key?(removed.local, "select")
    assert removed.local["tabs"].expanded == MapSet.new()
  end

  test "each byte may arrive separately and server defaults cannot replace edits" do
    {w, s} =
      for <<b <- File.read!("../examples/review.ndjson")>>, reduce: {%Wire{}, %Noka{}} do
        {w, s} -> Wire.feed(w, <<b>>, s, &step/2)
      end

    assert :ok == Wire.finish(w)
    assert s.rev == 3
    assert s.local["filter"].selection == {1, 3}
    assert HTML.render(s, "valve") =~ "value='pump'"
    assert Noka.interact(s, "gone", %{dirty: "x"}) == s
  end

  defp step({:ok, m}, s) do
    {:ok, next} = Noka.reduce(s, m)

    if next.rev == 1,
      do: Noka.interact(next, "filter", %{dirty: "pump", focus: true, selection: {1, 3}}),
      else: next
  end

  test "lifetime, model and depth limits" do
    root = %{"id" => "root", "type" => "stack", "children" => []}

    {:ok, s} =
      Noka.reduce(%Noka{}, %{
        "v" => 1,
        "view" => "test",
        "rev" => 1,
        "op" => "init",
        "root" => root
      })

    snapshot = %{
      "v" => 1,
      "view" => "test",
      "rev" => 2,
      "op" => "snapshot",
      "root" => root,
      "retired" => []
    }

    assert {:error, "E_DENIED"} = Noka.reduce(s, snapshot, "true")

    assert {:error, "E_LIMIT"} =
             Noka.reduce(s, %{snapshot | "retired" => Enum.map(1..8192, &"old#{&1}")}, true)

    deep =
      Enum.reduce(1..32, root, fn i, child -> %{root | "id" => "n#{i}", "children" => [child]} end)

    huge = %{"id" => "large", "type" => "text", "label" => String.duplicate("x", 4_194_304)}

    for node <- [deep, huge] do
      assert {:error, "E_LIMIT"} =
               Noka.reduce(s, %{
                 "v" => 1,
                 "view" => "test",
                 "rev" => 2,
                 "op" => "append",
                 "parent" => "root",
                 "node" => node
               })
    end

    assert {:ok, next} = Noka.reduce(s, %{snapshot | "retired" => ["b", "a"]}, true)
    assert {:error, "E_REV"} = Noka.reduce(next, %{snapshot | "retired" => ["a", "b"]}, true)
  end

  test "non-boolean confirmation and malformed grants fail closed" do
    scope = Map.merge(@binding, %{"action" => "read", "object" => "root", "permission" => "read"})
    event = %{"scope" => scope, "id" => "once", "rev" => 1, "input" => "x"}
    grant = %{scope: scope, sensitive: true, validate: fn _ -> true end}
    assert {:error, "E_DENIED"} = Gate.consume(%{}, grant, event, 1, "yes")
    assert {:error, "E_DENIED"} = Gate.consume(%{}, %{grant | validate: nil}, event, 1, true)
  end

  test "invalid idle limits and empty identities cannot open a session" do
    assert {:stop, "E_DENIED"} = Owner.init(binding: @binding, idle: :infinity)
    assert {:stop, "E_DENIED"} = Owner.init(binding: Map.put(@binding, "principal", ""))
  end

  test "overloaded owner disconnects before processing a backlog" do
    pid = start_supervised!({Owner, binding: @binding})
    ref = Process.monitor(pid)
    :ok = :sys.suspend(pid)
    frame = File.stream!("../fixtures/review.ndjson") |> Enum.at(0) |> JSON.decode!()

    requests =
      for _ <- 1..129, do: :gen_server.send_request(pid, {@binding, {:frame, frame, false}})

    :ok = :sys.resume(pid)
    assert {:reply, {:error, "E_LIMIT"}} = :gen_server.receive_response(hd(requests), 2000)
    assert_receive {:DOWN, ^ref, :process, ^pid, :normal}, 2000
  end
end
