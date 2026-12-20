defmodule Noka.StatesTest do
  use ExUnit.Case, async: true

  defp offline(s), do: Noka.HTML.render(s, "")

  if Code.ensure_loaded?(Noka.Tree) do
    alias Phoenix.HTML.Safe
    defp renderers, do: [&offline/1, &live/1]

    defp live(s) do
      Noka.Tree.render(%{model: s, node: s.root, query: ""})
      |> Safe.to_iodata()
      |> IO.iodata_to_binary()
    end
  else
    defp renderers, do: [&offline/1]
  end

  test "all component types replace content with status and restore the edited tree" do
    {:ok, s} = Noka.reduce(%Noka{}, JSON.decode!(File.read!("../fixtures/catalogue.ndjson")))
    s = Noka.interact(s, "input", %{dirty: "draft"})
    assert map_size(s.live) == 15

    for render <- renderers(), {id, {kind, _}} <- s.live do
      updated =
        Enum.reduce(~w(loading empty error), s, fn state, previous ->
          next = transition(previous, id, state)
          html = render.(next)

          assert html =~
                   ~r/<section id=['"]n-#{id}['"] class=['"]#{kind}['"]>\s*<p role=['"]status['"]>#{state}<\/p>\s*<\/section>/

          assert next.local == s.local
          next
        end)

      assert render.(transition(updated, id, "ready")) == render.(s)
    end
  end

  defp transition(s, id, state) do
    {:ok, next} =
      Noka.reduce(s, %{
        "v" => 1,
        "view" => "catalogue",
        "rev" => s.rev + 1,
        "op" => "set",
        "id" => id,
        "props" => %{"state" => state}
      })

    next
  end
end
