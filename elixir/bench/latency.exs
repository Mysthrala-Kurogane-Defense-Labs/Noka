s =
  Enum.reduce(File.stream!("../fixtures/review.ndjson"), %Noka{}, fn line, s ->
    {:ok, n} = Noka.reduce(s, JSON.decode!(line))
    n
  end)

{samples, _} =
  Enum.map_reduce(0..999, s, fn i, s ->
    lines =
      for rev <- (4 + i * 100)..(103 + i * 100),
          do:
            JSON.encode!(%{
              v: 1,
              view: "review",
              rev: rev,
              op: "set",
              id: "count",
              props: %{value: rev}
            })

    t = System.monotonic_time(:nanosecond)

    n =
      Enum.reduce(lines, s, fn line, s ->
        {:ok, m} = Noka.Wire.decode(line)
        {:ok, n} = Noka.reduce(s, m)
        n
      end)

    {div(System.monotonic_time(:nanosecond) - t, 100), n}
  end)

sorted = Enum.sort(samples)
IO.puts("1000 x 100 decode+set ns/op p50=#{Enum.at(sorted, 499)} p95=#{Enum.at(sorted, 949)}")
