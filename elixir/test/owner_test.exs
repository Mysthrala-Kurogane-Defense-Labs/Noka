defmodule Noka.OwnerTest do
  use ExUnit.Case, async: true

  test "owner binds tenant, view and session" do
    binding = %{"principal" => "one", "tenant" => "a", "session" => "s", "view" => "review"}
    pid = start_supervised!({Noka.Owner, binding: binding})
    init = File.stream!("../fixtures/review.ndjson") |> Enum.at(0) |> JSON.decode!()

    assert {:error, "E_DENIED"} =
             GenServer.call(pid, {%{binding | "tenant" => "b"}, {:frame, init, false}})

    assert {:ok, 1} = GenServer.call(pid, {binding, {:frame, init, false}})
  end
end
