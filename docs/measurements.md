# Local measurements

Windows x86_64, Ryzen 5 7600X, 12 logical CPUs, Rust 1.100.1, Elixir 1.20.5, OTP 29. One cold and one incremental build each with dependencies already cached and separate fresh output directories. Rust used cargo build --release --locked --offline. Elixir used MIX_ENV=prod mix compile --warnings-as-errors. The opposite tool was absent from PATH for each run. Both replayed the seed to revision 3.

| Run | Cold ms | Warm ms | Cold sampled working set bytes | Warm sampled working set bytes | Artifact bytes |
|---|---:|---:|---:|---:|---:|
| Rust minimal | 5278 | 153 | 545513472 | 17580032 | 424448 |
| Elixir minimal | 1430 | 670 | 102416384 | 88793088 | 57480 |

Development snapshot before the session owner was added. Sampled every 50 ms across newly started compiler processes by name. Short peaks may be missed. Artifact sizes represent a native CLI versus application BEAM files without the runtime. They are not equivalent distribution bundles.

Run make bench IMPL=all. Each stack prepares 1000 batches of 100 distinct set frames against the three-node fixture. Each sample divides elapsed decode and commit time by 100. Sorted samples 500 and 950 give p50 and p95 of batch means in ns/update. Individual Elixir timings were below the Windows clock resolution.

| Stack | p50 | p95 |
|---|---:|---:|
| Rust release | 2376 | 3993 |
| Elixir dev | 12288 | 19456 |

These are initial observations, not release thresholds. An earlier loaded run produced Rust p95 120241 ns. Repeat on dedicated hardware before making regression claims. No earlier release baseline exists.
