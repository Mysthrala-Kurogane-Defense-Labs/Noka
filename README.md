# Noka · ノカ

Noka validates, renders, and updates structured UI trees from complete, revisioned UTF-8 NDJSON messages while preserving local user interactions (focus, caret/selection, dirty inputs, filters, and expanded disclosures).

The Rust and Elixir/OTP implementations are completely independent and share only the wire contract ([spec/v1.md](spec/v1.md)), shared test fixtures (`fixtures/`), synthetic examples (`examples/`), and CSS design tokens (`design/tokens.css`). Both work offline with zero external LLM, CDN, account, or runtime JS bundler requirements.

GitHub is a one-way downstream distribution mirror for reviewed `main` commits and individually approved stable `vX.Y.Z` tags. Development, CI, and release decisions happen upstream in Forgejo. See [security reporting](SECURITY.md) and [STATUS.md](STATUS.md).

## Rust

Requires stable Rust (`rustc`, `cargo`, `rustfmt`, `clippy`). Workspace layout:

- `rust/core` (`noka-core`): Pure typed reducer, session `Pool`, and scoped `Gate`. Zero third-party dependencies, `#![forbid(unsafe_code)]`.
- `rust/html` (`noka-html`): Pure escaped HTML renderer (`render_fragment`, `render_with`, `render`). Depends only on `noka-core`, zero third-party dependencies, `#![forbid(unsafe_code)]`.
- `rust/app` (`noka`): NDJSON `Stream`/`decode`, CLI replay, reusable Axum `Hub`/`router`, authenticated `POST /event` adapter (`post::router`), optional interactive Studio (`--features studio`), read-only industrial preset (`--features industrial`), and portable `wasm32-unknown-unknown` verification.

From the repository root in a POSIX shell:

~~~sh
cd rust
cargo test --locked --features studio
cargo run --locked -p noka < ../fixtures/review.ndjson
cargo run --locked -p noka -- html < ../fixtures/catalogue.ndjson
cargo run --locked -p noka --features studio -- serve
~~~

Open `http://127.0.0.1:4141/` for the read-only synthetic OT evidence review (with SSE updates and no-JS GET fallback), or `http://127.0.0.1:4141/studio` for the native interactive studio backed by `noka_core::pool::Pool` and `noka_core::events::Gate`.

## Elixir

Requires Elixir 1.18+ (verified on Elixir 1.20.5 / OTP 29) with Hex and Rebar. Pure OTP core (`Noka`, `Noka.Wire`, `Noka.HTML`, `Noka.Gate`, `Noka.Owner`, `Noka.Sessions`) has zero runtime dependencies outside OTP. Optional web mode (`NOKA_WEB=1`) adds Phoenix LiveView (`Noka.Tree`, `Noka.ReviewLive`, `Noka.StudioLive`, `Noka.Server`).

From the repository root:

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

Open `http://127.0.0.1:4142/` for the Phoenix LiveView OT evidence review, or `http://127.0.0.1:4142/studio` for the native LiveView interactive studio backed by supervised `Noka.Sessions`, `Noka.Owner`, and `Noka.Gate`.

## Make targets and verification

GNU Make dispatches per stack without requiring the other toolchain:

~~~sh
make help
make build IMPL=rust FLAVOR=minimal
make build IMPL=rust FLAVOR=industrial
make build IMPL=rust FLAVOR=full
make build IMPL=elixir FLAVOR=web
make test IMPL=all FLAVOR=web
make conformance IMPL=all
make ci IMPL=all FLAVOR=web
make bench IMPL=all
rustup target add wasm32-unknown-unknown
make build IMPL=rust ARCH=wasm32
node browser/wasm.mjs
~~~

Flavor presets:
- `minimal`: Pure offline libraries and CLI.
- `industrial`: Offline libraries with read-only policy preset (studio routes disabled at compile time).
- `local`: Loopback web server for the read-only review.
- `web` / `full`: Web server with read-only OT review and interactive `/studio`.

Optional browser verification (Node + Playwright + Chrome, never required to build or run Noka):

~~~sh
npm ci --prefix browser --ignore-scripts
sh browser/parity.sh
sh browser/smoke.sh
~~~

See [spec/v1.md](spec/v1.md), [docs/components.md](docs/components.md), [docs/host.md](docs/host.md), [docs/dependencies.md](docs/dependencies.md), and [docs/measurements.md](docs/measurements.md). Licensed under [Apache-2.0](LICENSE).
