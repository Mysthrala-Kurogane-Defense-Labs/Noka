defmodule Noka.CLI do
  @moduledoc "Stream replay for stdin."
  alias Noka.Wire

  def main(args) do
    :ok = :io.setopts(:standard_io, encoding: :latin1)

    {w, s} =
      IO.binstream(:stdio, 4096)
      |> Enum.reduce({%Wire{}, %Noka{}}, fn b, {w, s} -> Wire.feed(w, b, s, &step/2) end)

    case Wire.finish(w) do
      :ok when s.rev > 0 ->
        IO.binwrite(
          if "html" in args,
            do: Noka.HTML.render(s, ""),
            else: JSON.encode!(%{rev: s.rev, root: s.root}) <> "\n"
        )

      _ ->
        fail("E_FRAME")
    end
  end

  defp step({:ok, m}, s) do
    case Noka.reduce(s, m) do
      {:ok, n} -> n
      {:error, e} -> fail(e)
    end
  end

  defp step({:error, e}, _), do: fail(e)

  @spec fail(binary()) :: no_return()
  defp fail(e) do
    IO.puts(:stderr, e)
    System.halt(1)
  end
end
