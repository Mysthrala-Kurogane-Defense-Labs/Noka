if Code.ensure_loaded?(Noka.Tree) do
  defmodule Noka.TreeTest do
    use ExUnit.Case, async: true
    alias Phoenix.HTML.Safe

    test "nested live catalogue uses escaped labels and local controls" do
      {:ok, s} = Noka.reduce(%Noka{}, JSON.decode!(File.read!("../fixtures/catalogue.ndjson")))

      s =
        s
        |> Noka.interact("checkbox", %{dirty: false})
        |> Noka.interact("input", %{dirty: "<draft>"})

      html =
        Noka.Tree.render(%{model: s, node: s.root, query: ""})
        |> Safe.to_iodata()
        |> IO.iodata_to_binary()

      assert html =~ "&lt;draft&gt;"
      assert html =~ "&lt;unsafe&gt;"
      refute html =~ "<script>"
      refute html =~ " checked"
      assert length(Regex.scan(~r/<svg /, html)) == 2
      assert length(Regex.scan(~r/<table>/, html)) == 3
      assert length(Regex.scan(~r/<details /, html)) == 12
    end
  end
end
