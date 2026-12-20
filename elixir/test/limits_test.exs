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

  test "full CRLF record and negative zero" do
    line =
      ~s({"v":1,"view":"test","rev":1,"op":"init","root":{"id":"m","type":"metric","label":"-0","value":-0}})

    {w, []} =
      Wire.feed(%Wire{}, String.pad_trailing(line, 65_536) <> "\r", [], fn x, a -> [x | a] end)

    {w, [{:ok, frame}]} = Wire.feed(w, "\n", [], fn x, a -> [x | a] end)
    assert frame["root"]["value"] === 0
    assert frame["root"]["label"] == "-0"
    assert Wire.finish(w) == :ok

    for invalid <- ["-0.0", "-0e1", "--0", "1-0"] do
      assert {:error, "E_FRAME"} = Wire.decode(String.replace(line, ":-0", ":" <> invalid))
    end
  end
end
