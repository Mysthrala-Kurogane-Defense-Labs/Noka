#!/bin/sh
set -eu
(cd rust && exec cargo run --locked --features web -- serve) &
rust=$!
(cd elixir && NOKA_WEB=1 exec mix run serve.exs) &
beam=$!
trap 'kill "$rust" "$beam" 2>/dev/null || true' EXIT
for port in 4141 4142; do
  curl -fsS --retry 60 --retry-delay 1 --retry-connrefused "http://127.0.0.1:$port/" >/dev/null
done
node browser/check.mjs
