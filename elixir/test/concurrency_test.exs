defmodule Noka.ConcurrencyTest do
  use ExUnit.Case, async: true

  @identity %{"session" => "reviewer", "tenant" => "a", "view" => "review", "principal" => "sam"}

  test "concurrent retries can reserve an event only once" do
    pid = start_supervised!({Noka.Owner, binding: @identity})
    frame = File.stream!("../fixtures/review.ndjson") |> Enum.at(0) |> JSON.decode!()
    assert {:ok, 1} = GenServer.call(pid, {@identity, {:frame, frame, false}})

    scope =
      Map.merge(@identity, %{"action" => "inspect", "object" => "root", "permission" => "read"})

    grant = %{scope: scope, sensitive: false, validate: &(&1 == "read")}
    event = %{"scope" => scope, "id" => "once", "input" => "read", "rev" => 1}
    request = {@identity, {:event, grant, event, false}}

    results =
      1..64
      |> Task.async_stream(fn _ -> GenServer.call(pid, request) end, max_concurrency: 16)
      |> Enum.frequencies()

    assert results == %{{:ok, :dispatch} => 1, {:ok, :retry} => 63}
  end

  test "capacity is returned on logout" do
    supervisor = start_supervised!({Noka.Sessions, limit: 1})
    {:ok, owner} = Noka.Sessions.open(supervisor, binding: @identity)
    assert {:error, "E_LIMIT"} = Noka.Sessions.open(supervisor, binding: @identity)
    assert :ok = Noka.Sessions.close(supervisor, owner)
    assert {:ok, _} = Noka.Sessions.open(supervisor, binding: @identity)
  end

  test "an idle owner expires without restarting" do
    pid = start_supervised!({Noka.Owner, binding: @identity, idle: 100})
    ref = Process.monitor(pid)
    assert_receive {:DOWN, ^ref, :process, ^pid, :normal}, 2000
  end
end
