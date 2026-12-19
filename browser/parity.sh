#!/bin/sh
set -eu
d=$(mktemp -d)
trap 'rm -rf "$d"' EXIT
export NOKA_WEB=0
(cd elixir && mix compile --warnings-as-errors)
for file in fixtures/*.ndjson examples/*.ndjson; do
  cargo run -q --manifest-path rust/Cargo.toml --locked -p noka < "$file" > "$d/rust"
  (cd elixir && mix run --no-compile replay.exs) < "$file" > "$d/elixir"
  node browser/compare.mjs "$d/rust" "$d/elixir"
done
