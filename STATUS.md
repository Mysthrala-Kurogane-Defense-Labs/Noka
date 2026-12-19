# Candidate status · 2026-12-19

Protocol 1, package 0.1.0, **not approved for 1.0**. Initial Windows x86_64 verification. See [measurements](docs/measurements.md) and [procedure](docs/workflows/acceptance/procedure.md).

| Command or gate | Evidence |
|---|---|
| make ci IMPL=all FLAVOR=web | Windows local pass. 9 Rust and 9 Elixir tests. Formatting, warnings as errors, Clippy all and pedantic, Credo strict, Dialyzer with zero errors or skips, Sobelow, RustSec, Hex retirement, OSV and Syft. |
| make conformance IMPL=all | Separate native runners. Seed splits, exact local edit, revision, duplicate rejection. |
| sh browser/parity.sh | Equal parsed trees for catalogue, seed and synthetic review. |
| make build IMPL=rust ARCH=wasm32 then node browser/wasm.mjs | V8 executed typed init and set, no imports. No general JS binding. |
| make build IMPL=elixir PROFILE=release | Windows minimal release assembled and decoder smoke returned :ok. |
| node browser/check.mjs | Chrome 159.0.8154.112, 12 cases at 360/768/1440, keyboard search, focus, no script fallback, cross-origin rejection and offline HTTP request checks. |
| make bench IMPL=all | Initial local batch measurements, no prior release baseline. |
| make check-mirror | Operator checkout only. Local disposable remotes passed. No public commit verified. |

## Outstanding gates

* Run both stacks on isolated Linux x86_64 and aarch64 and native macOS ARM64. Current Windows tool isolation used PATH filtering on a shared machine. Confirm protected Forgejo jobs, inspected logs and target release smoke tests.
* Complete per-component keyboard, screen reader and network interruption testing. Validate production host lifecycle, backpressure, idle limits and recovery under concurrency. The demos are read-only. General event authorization depends on the embedding host.
* Verify release artifact checksums and regression baselines on matching runners. No stable tag, public code export, package or release. A trusted external publishing runner, protected credentials, approval and remote object verification are still required.
