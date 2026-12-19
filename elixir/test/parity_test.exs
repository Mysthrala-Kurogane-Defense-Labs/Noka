defmodule Noka.ParityTest do
  use ExUnit.Case, async: true
  alias Noka.Wire
  @seed File.read!("../fixtures/review.ndjson")
  @expect JSON.decode!(File.read!("../fixtures/review.expected.json"))
  defp run({:ok, m}, s) do
    {:ok, n} = Noka.reduce(s, m)
    if n.rev == 1, do: Noka.interact(n, "filter", %{dirty: "pump", focus: true}), else: n
  end

  test "all splits" do
    for bytes <- [
          @seed,
          String.replace(@seed, "Filter", "ノカ"),
          String.replace(@seed, "\n", "\r\n")
        ],
        i <- 0..byte_size(bytes) do
      <<a::binary-size(^i), b::binary>> = bytes
      {wire, s} = Wire.feed(%Wire{}, a, %Noka{}, &run/2)
      {end_wire, last} = Wire.feed(wire, b, s, &run/2)
      assert :ok == Wire.finish(end_wire)
      assert last.rev == 3
      assert last.local["filter"] == %{dirty: "pump", focus: true}
      assert List.last(last.root["children"])["value"] == 2
      assert {:ok, ^last} = Noka.reduce(last, last.last)
      assert {:error, "E_ID"} = Noka.reduce(last, @expect["reject"]["frame"])
    end
  end

  test "invalid frames" do
    for bad <- [
          <<255>>,
          ~S({"a":1,"a":2}),
          ~S({"a":1.0}),
          ~S({"a":"\uD800"}),
          ~S({"a":9007199254740992})
        ] do
      assert {:error, "E_FRAME"} = Wire.decode(bad)
    end

    assert {:error, "E_LIMIT"} = Wire.decode(String.duplicate("[", 33))
    assert {:error, "E_LIMIT"} = Wire.decode(String.duplicate("x", 65_537))
  end
end
