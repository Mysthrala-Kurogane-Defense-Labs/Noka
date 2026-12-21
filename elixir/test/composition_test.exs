defmodule Noka.CompositionTest do
  use ExUnit.Case, async: true

  test "a group either commits together or leaves the draft unchanged" do
    [init, edit, add] = File.stream!("../examples/review.ndjson") |> Enum.map(&JSON.decode!/1)
    {:ok, start} = Noka.compose(%Noka{}, [init])
    draft = Noka.interact(start, "filter", %{dirty: "pump"})
    assert {:error, "E_REV"} = Noka.compose(draft, [edit, init])
    assert {:ok, final} = Noka.compose(draft, [edit, add])
    assert final.rev == 3
    assert final.local["filter"].dirty == "pump"
    assert Noka.HTML.render(final, "") =~ "cx='490'"
  end

  test "signed series, singleton and empty plots" do
    assert {100, [{30, 185, 120, -4}, {190, 100, 120, 0}, {350, 15, 120, 4}]} =
             Noka.HTML.geometry("bar", [-4, 0, 4])

    assert {185, [{250, 15, 360, 2}]} = Noka.HTML.geometry("line", [2])
    assert {185, []} = Noka.HTML.geometry("line", [])
  end
end
