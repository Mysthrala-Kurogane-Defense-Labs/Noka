defmodule Noka.LimitsTest do
  use ExUnit.Case, async: true
  alias Noka.Wire

  test "atomic limits, conflicting retries and snapshot identities" do
    root = %{"id" => "root", "type" => "stack", "children" => []}
    init = %{"v" => 1, "view" => "review", "rev" => 1, "op" => "init", "root" => root}
    {:ok, s} = Noka.reduce(%Noka{}, init)
    children = for n <- 1..2048, do: %{"id" => "item#{n}", "type" => "text", "label" => "x"}

    assert {:error, "E_LIMIT"} =
             Noka.reduce(%Noka{}, put_in(init, ["root", "children"], children))

    assert {:error, "E_REV"} = Noka.reduce(s, put_in(init, ["root", "type"], "grid"))
    child = hd(children)
    {:ok, live} = Noka.reduce(%Noka{}, put_in(init, ["root", "children"], [child]))
    new = %{root | "children" => [%{root | "id" => "section", "children" => [child]}]}

    assert {:error, "E_ID"} =
             Noka.reduce(
               live,
               %{
                 "v" => 1,
                 "op" => "snapshot",
                 "view" => "review",
                 "rev" => 4,
                 "root" => new,
                 "retired" => []
               },
               true
             )
  end

  test "discard oversize until newline and detect partial EOF" do
    {w, events} =
      Wire.feed(%Wire{}, String.duplicate("a", 65_537) <> "\n{", [], fn x, a -> [x | a] end)

    assert events == [{:error, "E_LIMIT"}]
    assert Wire.finish(w) == {:error, "E_FRAME"}
  end
end
