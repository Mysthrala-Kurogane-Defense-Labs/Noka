# Changelog

## 1.0.1

Complete Protocol 1 implementation across independent Rust and Elixir/OTP stacks:

- **Rich Protocol 1 component schemas (`spec/v1.md`)**: Backward-compatible optional fields for real applications—multi-column structured `table` (`columns` + `rows`), host-allowlisted `button` (`action` + `object`, deny-by-default disabled), human-readable `tabs` labels with unified `expanded` parity across Rust HTML, Elixir HTML, and Phoenix HEEx, `metric` `unit`, `line`/`bar` X-axis `labels` and `unit`, `input` `placeholder`, declarative `filter_target`, and container `label`.
- **Clean Rust workspace separation**: Extracted zero-dependency `noka-html` crate (`#![forbid(unsafe_code)]`) with decoupled `render_fragment`, added reusable Axum `noka::web::Hub` + `noka::web::router`, expanded `wasm32-unknown-unknown` portable verification across `noka-core` + `noka-html` + wire decoder + `Gate` + `Pool`, and separated `industrial`, `local`, `web`, and `studio` feature presets.
- **Native interactive Studio in both languages**: Added `/studio` in Rust (Axum + `Pool` + `Gate`) and Elixir (Phoenix LiveView + `Noka.Sessions` + `Noka.Owner` + `Noka.Gate`) with zero Python or Node runtime dependencies.
- **In-repo property-based tests & security**: Added deterministic 300-session / 400-byte-stream property test suites in both Rust (`rust/app/tests/property.rs`) and Elixir (`elixir/test/property_test.exs`), upgraded `plug` to `1.21.0` (`EEF-CVE-2026-155471`), aligned `make bench` to Elixir `MIX_ENV=prod`, and harmonized all release documentation.

## 1.0.0

Initial Protocol 1 release (`f51b206`) with independent Rust and Elixir reducers, NDJSON framing, 15 HTML/HEEx components, synthetic OT evidence review demos, scoped event gates, bounded session pools/supervisors, and Linux/Windows x86_64 + portable WASM verification.

## Migration policy

The wire protocol version (`v`) is independent of library package versions. Unknown protocol versions are rejected with `E_VERSION`. Breaking changes to required fields, types, defaults, or identity semantics require a new protocol version and paired migration fixtures. Roll out readers before writers, reauthorize, and initialize the new view from a translated snapshot preserving retired IDs. Never silently reinterpret buffered frames across protocol versions.
