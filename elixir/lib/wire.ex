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

  defp buffer(s, b) when byte_size(s.buf) + byte_size(b) == 65_537 and b != "" do
    if :binary.last(b) == 13, do: %{s | buf: s.buf <> b}, else: %{s | overflow: true}
  end

  defp buffer(s, b) when byte_size(s.buf) + byte_size(b) > 65_537, do: %{s | overflow: true}
  defp buffer(s, b), do: %{s | buf: s.buf <> b}
  def finish(%{overflow: true}), do: {:error, "E_LIMIT"}
  def finish(%{buf: ""}), do: :ok
  def finish(_), do: {:error, "E_FRAME"}
  def decode(<<line::binary-size(65_536), 13>>), do: decode(line)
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

    cond do
      not Regex.match?(~r/\A[ \t\r]*\z/, tail) -> {:error, "E_FRAME"}
      null?(m) -> {:error, "E_FRAME"}
      not is_map(m) -> {:error, "E_SCHEMA"}
      true -> {:ok, m}
    end
  rescue
    _ -> {:error, "E_FRAME"}
  catch
    code -> {:error, code}
  end

  defp null?(:null), do: true
  defp null?(m) when is_map(m), do: Enum.any?(m, fn {_, v} -> null?(v) end)
  defp null?(xs) when is_list(xs), do: Enum.any?(xs, &null?/1)
  defp null?(_), do: false
  defp integer(s) when byte_size(s) > 17, do: throw("E_FRAME")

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
