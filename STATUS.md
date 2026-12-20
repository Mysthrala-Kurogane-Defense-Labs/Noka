# Protocol 1 acceptance

This source tree targets 1.0. Release authorization requires successful checks on the exact candidate. Versions in manifests alone do not attest a release. See the [run record](docs/workflows/acceptance/runs/2026-12-19-routing.md), [measurements](docs/measurements.md) and [procedure](docs/workflows/acceptance/procedure.md).

| Target | Required evidence |
|---|---|
| Linux x86_64 | Two isolated Forgejo native container jobs, locked web builds, CI, minimal releases and benchmarks. |
| Windows x86_64 | Two trusted local checks against a fresh export of the exact revision with separate tool paths. |
| wasm32-unknown-unknown | Portable typed reducer assertions executed in V8 with zero imports. |
| Browser | Compare parsed models, inspect the catalogue, run keyboard and network tests at 360/768/1440 with and without scripts. |
| Linux ARM64 and macOS | Omitted by owner for this cycle. No support claim. |

## Reproduce

Run make build, make ci and make bench with IMPL=rust or IMPL=elixir and FLAVOR=web. Run make build PROFILE=release per native stack. Use make build ARCH=wasm32 IMPL=rust followed by node browser/wasm.mjs. The dedicated browser runner uses npm ci --prefix browser --ignore-scripts, sh browser/parity.sh and sh browser/smoke.sh. The operator tests disposable Git repositories with make check-mirror.

## Evidence boundaries

The automated accessibility checks include axe, keyboard interaction, focus retention and semantic tables. No manual screen reader review is implied. Host integrations remain responsible for authentication, policy and durable external effects. Distribution requires independent history review, matching protected main and stable tag objects and verification of the public destination. No make target publishes code or packages.

## Maintenance after 1.0.0

The published tag predates the recursive live catalogue, SSE resume and the CRLF boundary regression tests. Run the web tests in each stack and the browser smoke suite above to check these changes. The extra stream test exercises stale revisions, nested fields, disclosures and backward selection. Fresh exact-commit CI and distribution verification remain required for a patch release.
