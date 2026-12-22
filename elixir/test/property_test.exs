defmodule Noka.PropertyTest do
  use ExUnit.Case, async: true
  alias Noka.{HTML, Wire}

  @states ~w(ready loading empty error)

  defp leaf_node(id, idx, rng) do
    case rem(idx, 8) do
      0 ->
        {val, rng} = :rand.uniform_s(1000, rng)

        {%{
           "id" => id,
           "type" => "metric",
           "label" => "Metric #{id}",
           "value" => val - 500,
           "unit" => "kPa"
         }, rng}

      1 ->
        {%{
           "id" => id,
           "type" => "input",
           "label" => "Input #{id}",
           "value" => "",
           "placeholder" => "Type here"
         }, rng}

      2 ->
        {b, rng} = :rand.uniform_s(2, rng)
        {%{"id" => id, "type" => "checkbox", "label" => "Check #{id}", "value" => b == 1}, rng}

      3 ->
        {%{
           "id" => id,
           "type" => "select",
           "label" => "Select #{id}",
           "items" => ["a", "b"],
           "value" => "a"
         }, rng}

      4 ->
        {%{
           "id" => id,
           "type" => "button",
           "label" => "Act #{id}",
           "action" => "do_step",
           "object" => id
         }, rng}

      5 ->
        {%{
           "id" => id,
           "type" => "table",
           "label" => "Table #{id}",
           "columns" => ["Col A", "Col B"],
           "rows" => [["v1", "v2"]]
         }, rng}

      6 ->
        {%{
           "id" => id,
           "type" => "bar",
           "label" => "Bar #{id}",
           "labels" => ["X", "Y"],
           "items" => [-5, 12],
           "unit" => "dB"
         }, rng}

      _ ->
        {%{"id" => id, "type" => "text", "label" => "Note #{id}"}, rng}
    end
  end

  test "300 randomized multi-step sessions preserve atomic and identity invariants" do
    rng = :rand.seed_s(:exsss, {101, 202, 303})

    Enum.reduce(1..300, rng, fn trial, rng ->
      init = %{
        "v" => 1,
        "view" => "prop",
        "rev" => 1,
        "op" => "init",
        "root" => %{
          "id" => "root",
          "type" => "stack",
          "label" => "Trial #{trial}",
          "children" => []
        }
      }

      {:ok, s} = Noka.reduce(%Noka{}, init)

      {_s, _live, _ret, _seq, next_rng} =
        Enum.reduce(1..16, {s, MapSet.new(["root"]), MapSet.new(), 0, rng}, fn _,
                                                                               {s, live, retired,
                                                                                seq, rng} ->
          {op, rng} = :rand.uniform_s(7, rng)

          {s, live, retired, seq, rng} =
            case op do
              o when o in [1, 2] ->
                seq = seq + 1
                id = "n#{seq}"
                {k, rng} = :rand.uniform_s(8, rng)
                {node, rng} = leaf_node(id, k, rng)

                frame = %{
                  "v" => 1,
                  "view" => "prop",
                  "rev" => s.rev + 1,
                  "op" => "append",
                  "parent" => "root",
                  "node" => node
                }

                assert {:ok, next} = Noka.reduce(s, frame)
                next = Noka.interact(next, id, %{dirty: "draft_#{seq}"})
                {next, MapSet.put(live, id), retired, seq, rng}

              3 ->
                ids = MapSet.to_list(live)
                {i, rng} = :rand.uniform_s(length(ids), rng)
                {si, rng} = :rand.uniform_s(length(@states), rng)
                target = Enum.at(ids, i - 1)
                st = Enum.at(@states, si - 1)

                frame = %{
                  "v" => 1,
                  "view" => "prop",
                  "rev" => s.rev + 1,
                  "op" => "set",
                  "id" => target,
                  "props" => %{"state" => st}
                }

                assert {:ok, next} = Noka.reduce(s, frame)
                {next, live, retired, seq, rng}

              4 ->
                removable = live |> MapSet.delete("root") |> MapSet.to_list()

                if removable == [] do
                  {s, live, retired, seq, rng}
                else
                  {i, rng} = :rand.uniform_s(length(removable), rng)
                  target = Enum.at(removable, i - 1)

                  frame = %{
                    "v" => 1,
                    "view" => "prop",
                    "rev" => s.rev + 1,
                    "op" => "remove",
                    "id" => target
                  }

                  assert {:ok, next} = Noka.reduce(s, frame)
                  refute Map.has_key?(next.local, target)
                  {next, MapSet.delete(live, target), MapSet.put(retired, target), seq, rng}
                end

              5 ->
                reuse = List.first(MapSet.to_list(retired)) || "root"
                {node, rng} = leaf_node(reuse, 0, rng)

                frame = %{
                  "v" => 1,
                  "view" => "prop",
                  "rev" => s.rev + 1,
                  "op" => "append",
                  "parent" => "root",
                  "node" => node
                }

                assert {:error, "E_ID"} = Noka.reduce(s, frame)
                {s, live, retired, seq, rng}

              6 ->
                frame = %{
                  "v" => 1,
                  "view" => "prop",
                  "rev" => s.rev + 3,
                  "op" => "set",
                  "id" => "root",
                  "props" => %{"state" => "ready"}
                }

                assert {:error, "E_REV"} = Noka.reduce(s, frame)
                {s, live, retired, seq, rng}

              _ ->
                snap = %{
                  "v" => 1,
                  "view" => "prop",
                  "rev" => s.rev + 4,
                  "op" => "snapshot",
                  "root" => s.root,
                  "retired" => MapSet.to_list(retired)
                }

                assert {:error, "E_DENIED"} = Noka.reduce(s, snap, false)
                assert {:ok, next} = Noka.reduce(s, snap, true)
                {next, live, retired, seq, rng}
            end

          assert MapSet.new(Map.keys(s.live)) == live
          assert HTML.render_fragment(s) =~ "data-rev='#{s.rev}'"
          {s, live, retired, seq, rng}
        end)

      next_rng
    end)
  end

  test "400 random byte streams never crash wire decoding or reducer" do
    for _ <- 1..400 do
      len = :rand.uniform(160)
      bytes = :crypto.strong_rand_bytes(len)
      split = :rand.uniform(len + 1) - 1
      <<a::binary-size(^split), b::binary>> = bytes

      step = fn res, s ->
        case res do
          {:ok, m} ->
            case Noka.reduce(s, m) do
              {:ok, next} -> next
              {:error, _} -> s
            end

          {:error, _} ->
            s
        end
      end

      {w, s} = Wire.feed(%Wire{}, a, %Noka{}, step)
      {w, _s} = Wire.feed(w, b, s, step)
      _ = Wire.finish(w)
    end
  end

  test "rich schema validation, deny-by-default and allowlisted actions" do
    frames =
      File.stream!("../fixtures/rich.ndjson")
      |> Enum.map(fn line ->
        {:ok, m} = Wire.decode(String.trim_trailing(line))
        m
      end)

    assert {:ok, s} = Noka.compose(%Noka{}, frames)
    assert s.rev == 3

    for bad <- [
          ~s({"v":1,"view":"rich","rev":4,"op":"append","parent":"root","node":{"id":"badb","type":"button","label":"X","object":"m1"}}),
          ~s({"v":1,"view":"rich","rev":4,"op":"append","parent":"root","node":{"id":"badt","type":"table","label":"T","items":["a"],"columns":["C"],"rows":[["a"]]}}),
          ~s({"v":1,"view":"rich","rev":4,"op":"append","parent":"root","node":{"id":"badr","type":"table","label":"T","columns":["A","B"],"rows":[["only_one"]]}}),
          ~s({"v":1,"view":"rich","rev":4,"op":"append","parent":"root","node":{"id":"badc","type":"line","label":"L","labels":["T1"],"items":[1,2]}})
        ] do
      {:ok, m} = Wire.decode(bad)
      assert {:error, "E_SCHEMA"} = Noka.reduce(s, m)
    end

    denied = HTML.render_fragment(s)

    assert denied =~
             "data-noka-action='ack_item' data-noka-object='m1' data-noka-node='act' disabled"

    assert denied =~ "<summary>Metrics</summary>"
    assert denied =~ "<th scope='col'>Name</th>"
    assert denied =~ "ops/s"

    allowed = HTML.render_fragment(s, allowed_actions: MapSet.new(["ack_item:m1"]))

    assert allowed =~
             "data-noka-action='ack_item' data-noka-object='m1' data-noka-node='act'>Acknowledge</button>"
  end
end
