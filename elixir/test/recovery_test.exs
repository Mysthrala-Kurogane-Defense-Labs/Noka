defmodule Noka.RecoveryTest do
  use ExUnit.Case, async: true
  alias Noka.Gate

  test "scoped one-time grant" do
    scope = Map.new(~w(principal tenant session view object permission action), &{&1, &1})
    grant = %{scope: scope, sensitive: true, validate: &(&1 == "read")}
    event = %{"id" => "once", "rev" => 3, "scope" => scope, "input" => "read"}
    assert {:error, "E_DENIED"} = Gate.consume(%{}, grant, event, 3, false)

    assert {:error, "E_DENIED"} =
             Gate.consume(%{}, grant, put_in(event, ["scope", "tenant"], "other"), 3, true)

    assert {:dispatch, used} = Gate.consume(%{}, grant, event, 3, true)
    assert {:retry, ^used} = Gate.consume(used, grant, event, 4, true)
  end

  test "recovery, removal and retirement" do
    s =
      Enum.reduce(File.stream!("../fixtures/review.ndjson"), %Noka{}, fn line, s ->
        {:ok, n} = Noka.reduce(s, JSON.decode!(line))
        n
      end)

    a = Noka.interact(s, "filter", %{dirty: "pump", pending: "one"})
    assert s.local == %{}
    assert a == Noka.acknowledge(a, "filter", "other")
    assert is_nil(Noka.acknowledge(a, "filter", "one").local["filter"][:dirty])
    msg = %{"v" => 1, "view" => "review", "rev" => 4, "op" => "remove", "id" => "filter"}
    assert {:error, "E_VERSION"} = Noka.reduce(a, %{msg | "v" => 2})
    assert {:error, "E_PARENT"} = Noka.reduce(a, %{msg | "id" => "missing"})
    assert {:error, "E_REV"} = Noka.reduce(a, %{msg | "rev" => 7})

    snap = %{
      "v" => 1,
      "view" => "review",
      "rev" => 7,
      "op" => "snapshot",
      "root" => a.root,
      "retired" => []
    }

    assert {:error, "E_DENIED"} = Noka.reduce(a, snap)
    assert {:ok, b} = Noka.reduce(a, snap, true)
    assert b.local == a.local
    assert {:ok, c} = Noka.reduce(b, %{msg | "rev" => 8})
    assert c.local == %{}
    assert {:error, "E_ID"} = Noka.reduce(c, %{snap | "rev" => 9}, true)
  end
end
