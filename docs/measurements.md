# Measurements

All latency benchmarks run `make bench IMPL=all`: 1,000 batches of 100 distinct `set` NDJSON frames (100,000 decode + commit updates total) against the three-node seed fixture. Each sample is the batch mean in nanoseconds per update; sorted indices 500 and 950 report p50 and p95. Both stacks run in optimized production builds (Rust `--release`, Elixir `MIX_ENV=prod`).

## Windows x86_64

Hardware: AMD Ryzen 5 7600X (12 logical CPUs), Windows x86_64, Rust 1.100.1, Elixir 1.20.5, Erlang/OTP 29.

| Stack | Profile | Samples | p50 (ns/op) | p95 (ns/op) |
|---|---|---:|---:|---:|
| Rust (`noka` + `noka-core`) | `--release` | 1,000 × 100 | 2,423 | 3,177 |
| Elixir (`Noka` + `Noka.Wire`) | `MIX_ENV=prod` | 1,000 × 100 | 13,312 | 19,456 |

Reference isolated cold/warm build snapshot on the same host (cached dependencies, opposite toolchain absent from `PATH`):

| Run | Cold build (ms) | Warm build (ms) | Cold sampled working set (bytes) | Warm sampled working set (bytes) | Artifact (bytes) |
|---|---:|---:|---:|---:|---:|
| Rust minimal (`--release`) | 5,278 | 153 | 545,513,472 | 17,580,032 | 424,448 (CLI exe) |
| Elixir minimal (`MIX_ENV=prod`) | 1,430 | 670 | 102,416,384 | 88,793,088 | 57,480 (app BEAMs) |

## Linux x86_64

Hardware: Intel Xeon E5-2640 (3 vCPU, 3 GiB RAM, isolated Linux container), Linux x86_64, pinned single scheduler, 1,000 × 100 batches across 12 runs:

| Stack | Profile | p50 median (ns/op) | p95 median (ns/op) | Release artifact |
|---|---|---:|---:|---|
| Rust | `--release` | 12,455 | 21,043 | 1.63 MiB native binary |
| Elixir | `MIX_ENV=prod` | 124,227 | 198,359 | 77.44 MiB OTP release (includes ERTS) |

Fresh Linux CI benchmark output is also emitted on every protected `main` run via `make bench IMPL=<stack>`. Artifact sizes are not directly comparable across stacks because an OTP release bundles the Erlang runtime while the Rust binary links against system libc.
