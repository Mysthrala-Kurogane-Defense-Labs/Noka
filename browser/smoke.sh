#!/bin/sh
set -eu
mkdir -p artifacts
cmp design/tokens.css elixir/priv/static/tokens.css
(cd rust && cargo build --locked --features studio)
(cd elixir && NOKA_WEB=1 mix compile --warnings-as-errors)
rust/target/debug/noka html < fixtures/catalogue.ndjson > artifacts/rust.html
(cd elixir && NOKA_WEB=1 mix run --no-compile replay.exs html) < fixtures/catalogue.ndjson > artifacts/elixir.html
node browser/catalogue.mjs
rust/target/debug/noka serve &
rust=$!
(cd elixir && NOKA_WEB=1 exec mix run --no-compile serve.exs) &
beam=$!
trap 'kill "$rust" "$beam" 2>/dev/null || true' EXIT
for port in 4141 4142; do
  curl -fsS --retry 60 --retry-delay 1 --retry-connrefused "http://127.0.0.1:$port/" >/dev/null
done
node browser/check.mjs
node browser/reconnect.mjs
node browser/stream.mjs
node browser/studio.mjs
