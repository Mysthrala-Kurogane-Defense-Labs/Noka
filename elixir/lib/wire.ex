defmodule Noka.Wire do
  @moduledoc "Bounded LF framing and strict OTP JSON decoding."
  defstruct buf: "", overflow: false

  def feed(stream, bytes, acc, fun) do
    case :binary.match(bytes, "\n") do
      :nomatch ->
        {buffer(stream, bytes), acc}

      {i, 1} ->
        <<line::binary-size(^i), 10, rest::binary>> = bytes
        packet = buffer(stream, line)
        result = if packet.overflow, do: {:error, "E_LIMIT"}, else: decode(packet.buf)
        feed(%__MODULE__{}, rest, fun.(result, acc), fun)
    end
  end

  defp buffer(s, b) when byte_size(s.buf) + byte_size(b) > 65_536, do: %{s | overflow: true}
  defp buffer(s, b), do: %{s | buf: s.buf <> b}
  def finish(%{overflow: true}), do: {:error, "E_LIMIT"}
  def finish(%{buf: ""}), do: :ok
  def finish(_), do: {:error, "E_FRAME"}
  def decode(bytes) when byte_size(bytes) > 65_536, do: {:error, "E_LIMIT"}

  def decode(bytes) do
    depth(bytes, 0, false)

    {m, _, tail} =
      :json.decode(bytes, nil, %{
        object_start: fn _ -> %{} end,
        object_push: fn k, v, a ->
          if Map.has_key?(a, k), do: throw("E_FRAME"), else: Map.put(a, k, v)
        end,
        object_finish: fn x, a -> {x, a} end,
        float: fn _ -> throw("E_FRAME") end,
        integer: &integer/1
      })

    if tail =~ ~r/\A[ \t\r]*\z/ and is_map(m), do: {:ok, m}, else: {:error, "E_FRAME"}
  rescue
    _ -> {:error, "E_FRAME"}
  catch
    code -> {:error, code}
  end

  defp integer(s) do
    i = String.to_integer(s)
    if abs(i) > 9_007_199_254_740_991, do: throw("E_FRAME"), else: i
  end

  defp depth(_, n, _) when n > 32, do: throw("E_LIMIT")
  defp depth(<<>>, _, _), do: :ok
  defp depth(<<92, _, r::binary>>, n, true), do: depth(r, n, true)
  defp depth(<<34, r::binary>>, n, q), do: depth(r, n, not q)
  defp depth(<<b, r::binary>>, n, false) when b in [91, 123], do: depth(r, n + 1, false)
  defp depth(<<b, r::binary>>, n, false) when b in [93, 125], do: depth(r, n - 1, false)
  defp depth(<<_, r::binary>>, n, q), do: depth(r, n, q)
end
