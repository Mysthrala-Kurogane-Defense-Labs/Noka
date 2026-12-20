defmodule Noka.AuthorizationTest do
  use ExUnit.Case, async: true
  alias Noka.Owner
  @binding %{"session" => "s", "principal" => "p", "tenant" => "t", "view" => "review"}

  test "recheck the full binding and confirmation even on retries" do
    pid = start_supervised!({Owner, binding: @binding})

    scope =
      Map.merge(@binding, %{"action" => "inspect", "object" => "filter", "permission" => "read"})

    grant = %{scope: scope, sensitive: true, validate: &(&1 == "read")}
    event = %{"scope" => scope, "id" => "once", "rev" => 1, "input" => "read"}
    invoke = fn g, e, c -> GenServer.call(pid, {@binding, {:event, g, e, c}}) end
    assert {:error, "E_REV"} = invoke.(grant, %{event | "rev" => 0}, true)
    init = File.stream!("../fixtures/review.ndjson") |> Enum.at(0) |> JSON.decode!()
    assert {:ok, 1} = GenServer.call(pid, {@binding, {:frame, init, false}})

    for key <- Map.keys(scope) do
      altered = Map.put(scope, key, "other")
      assert {:error, "E_DENIED"} = invoke.(grant, %{event | "scope" => altered}, true)
    end

    for key <- Map.keys(@binding) do
      altered = Map.put(scope, key, "other")

      assert {:error, "E_DENIED"} =
               invoke.(%{grant | scope: altered}, %{event | "scope" => altered}, true)
    end

    assert {:error, "E_DENIED"} = invoke.(grant, %{event | "input" => "write"}, true)
    assert {:error, "E_DENIED"} = invoke.(grant, event, false)
    assert :dispatch = invoke.(grant, event, true)
    assert {:error, "E_DENIED"} = invoke.(grant, event, false)
    assert {:error, "E_DENIED"} = invoke.(nil, event, true)
    assert {:error, "E_DENIED"} = invoke.(grant, %{event | "rev" => 2}, true)
    assert :retry = invoke.(grant, event, true)
  end
end
