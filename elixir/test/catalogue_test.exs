defmodule Noka.CatalogueTest do
  use ExUnit.Case, async: true

  test "all components and escaping" do
    {:ok, s} = Noka.reduce(%Noka{}, JSON.decode!(File.read!("../fixtures/catalogue.ndjson")))
    html = Noka.HTML.render(s, "")
    refute html =~ "<script>"
    assert html =~ "&lt;unsafe&gt;"
    assert length(Regex.scan(~r/<svg /, html)) == 2
    assert length(Regex.scan(~r/<table>/, html)) == 3
  end

  test "arbitrary binary fragments remain bounded" do
    for n <- 1..512 do
      b = :crypto.strong_rand_bytes(n)
      {w, _} = Noka.Wire.feed(%Noka.Wire{}, b, nil, fn _, _ -> nil end)
      assert byte_size(w.buf) <= n
    end
  end
end
