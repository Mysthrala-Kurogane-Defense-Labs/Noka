# Noka · ノカ

Noka applies complete, revisioned NDJSON messages to a local view. The Rust and Elixir libraries are independent. Both render ordinary HTML, retain local edits and reject invalid changes atomically. The demonstration uses synthetic records only.

GitHub is the downstream mirror for reviewed main commits and individually approved stable tags. Development, CI and release decisions happen upstream. Do not send private evidence or credentials. See [security reporting](SECURITY.md) and the [acceptance record](STATUS.md).

## Rust

Use stable Rust with Cargo, rustfmt and Clippy. From the repository root in a POSIX shell:

~~~sh
cd rust
cargo test --locked
cargo run --locked -p noka < ../fixtures/review.ndjson
cargo run --locked -p noka -- html < ../fixtures/catalogue.ndjson
cargo run --locked -p noka --features web -- serve
~~~

Open http://127.0.0.1:4141/ and type pump. The count changes after two seconds. A source note follows. SSE carries escaped form snapshots rendered from the synthetic model. To embed, feed bytes to noka::Stream and send each complete frame to noka_core::Session::apply. Keep one session per authorized identity and view. The core has no third-party dependencies.

## Elixir

Use Elixir 1.20 and OTP 29 with Hex and Rebar installed. From the root:

~~~sh
cd elixir
mix deps.get --check-locked
mix test --warnings-as-errors
mix run replay.exs < ../fixtures/review.ndjson
mix run replay.exs html < ../fixtures/catalogue.ndjson
export NOKA_WEB=1
mix deps.get --check-locked
mix run serve.exs
~~~

Open http://127.0.0.1:4142/ for LiveView. The pure path uses Noka.Wire.feed/4, Noka.reduce/3 and Noka.HTML.render/2. Stop the example with Ctrl+C. For offline use, cache the locked dependencies first. Neither runtime needs a browser build tool, an account or a network service.

## Make and tests

GNU Make dispatches to each project. On Windows put Git for Windows bin on PATH for the shell tests. Use the same architecture as the Elixir release target. In PowerShell, use Get-Content for line-oriented replay or a POSIX shell for exact bytes.

~~~sh
make help
make build IMPL=rust
make build IMPL=elixir FLAVOR=web
make test IMPL=all
make conformance IMPL=all
make ci IMPL=all FLAVOR=web
make bench IMPL=all
rustup target add wasm32-unknown-unknown
make build IMPL=rust ARCH=wasm32
node browser/wasm.mjs
~~~

Minimal and industrial select offline libraries with no industrial writes. Web, local and full add the read-only server. These are policy presets with shared feature sets. Use make dev for one stack at a time. Rust cross-builds need the target standard library, linker and sysroot. CI requires cargo-audit, OSV-Scanner and Syft. Browser-only checks use Node, Playwright and installed stable Chrome. Run npm ci --prefix browser --ignore-scripts, sh browser/parity.sh, then sh browser/smoke.sh on Linux with both ports free. The harness launches the demos, runs keyboard, accessibility and simulated network loss checks, then stops the servers.

See the [wire contract](spec/v1.md), [host guide](docs/host.md), [component guide](docs/components.md), [dependency inventory](docs/dependencies.md) and [measurements](docs/measurements.md). Licensed under [Apache 2.0](LICENSE).
