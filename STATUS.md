# Protocol 1 Acceptance Status

Noka `1.0.1` implements Protocol 1 (`v=1`, independent of package version) independently in Rust (`noka-core`, `noka-html`, `noka`) and Elixir/OTP (`Noka`, `Noka.Wire`, `Noka.HTML`, `Noka.Gate`, `Noka.Owner`, `Noka.Sessions`, plus optional Phoenix LiveView).

| Target | Verification status | Evidence |
|---|---|---|
| Linux x86_64 | Verified | Isolated Forgejo native container jobs (`rust` without Mix, `elixir` without Cargo): locked builds, formatting, Clippy pedantic / Credo strict / Dialyzer / Sobelow, native unit + property suites, audits, SBOMs, release smoke tests, and benchmarks. |
| Windows x86_64 | Verified | Isolated local runs with the opposite toolchain removed from PATH: Rust & Elixir builds, full test + property suites, audits, SBOMs, release builds, and benchmarks. |
| `wasm32-unknown-unknown` | Verified | Full portable Rust subset (`noka-core` + `noka-html` + `noka` wire decoder, `Gate`, and `Pool`) compiled with `#![forbid(unsafe_code)]` and executed in V8 with zero imports (`browser/wasm.mjs`). |
| Browser (Chrome + Playwright + axe) | Verified | Cross-stack model parity (`browser/parity.sh`), 15-component catalogue in light/dark/reduced-motion (`browser/catalogue.mjs`), 12 review combinations at 360/768/1440 px with and without JS (`browser/check.mjs`), network loss & reconnect (`browser/reconnect.mjs`), SSE resumption (`browser/stream.mjs`), and native interactive Studio in both Rust and Elixir (`browser/studio.mjs`). |
| Linux ARM64 and macOS ARM64 | Unverified (waived by owner) | No native ARM64 or macOS runner is provisioned for this release cycle. Not claimed as supported. |

## Reproduce

~~~sh
make build IMPL=rust FLAVOR=web
make ci IMPL=rust FLAVOR=web
make build IMPL=rust PROFILE=release
make bench IMPL=rust

make build IMPL=elixir FLAVOR=web
make ci IMPL=elixir FLAVOR=web
make build IMPL=elixir PROFILE=release
make bench IMPL=elixir

make build IMPL=rust ARCH=wasm32
node browser/wasm.mjs

npm ci --prefix browser --ignore-scripts
sh browser/parity.sh
sh browser/smoke.sh
make check-mirror
~~~

## Scope boundaries

- Automated accessibility verification uses `axe-core`, keyboard interaction, focus/selection retention, and semantic HTML tables. Manual screen-reader testing remains outside automated CI.
- `wasm-bindgen` is intentionally omitted because its macro expansion emits `unsafe` inside first-party crates, violating `#![forbid(unsafe_code)]`. Browser updates use the audited first-party JS bridge (`review.js` / `connect.js`), while the portable Rust subset compiles and executes cleanly in V8 with zero imports.
- Host applications remain responsible for authentication, TLS termination, policy evaluation, and durable external effects. No `make` target publishes code, tags, or packages.
