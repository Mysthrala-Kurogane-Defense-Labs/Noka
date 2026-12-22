# Dependency inventory

Windows x86_64, all web features. Source bytes sum regular files in each resolved package directory. They measure local storage, not linked size. Rust unsafe counts are lexical matches in .rs sources, including comments, examples, tests and inactive platform code. They are a review index, not a proof of runtime reachability.

| Package | Version | Source bytes | unsafe tokens |
|---|---|---:|---:|
| atomic-waker | 1.1.2 | 39106 | 4 |
| axum | 0.8.9 | 841741 | 0 |
| axum-core | 0.5.6 | 118623 | 0 |
| bytes | 1.12.2 | 415948 | 174 |
| form_urlencoded | 1.2.3 | 27775 | 3 |
| futures-core | 0.3.34 | 46884 | 8 |
| futures-macro | 0.3.34 | 40706 | 2 |
| futures-task | 0.3.34 | 40315 | 65 |
| futures-util | 0.3.34 | 879400 | 138 |
| http | 1.6.0 | 541555 | 66 |
| http-body | 1.1.0 | 24228 | 2 |
| http-body-util | 0.1.5 | 85873 | 1 |
| httparse | 1.10.1 | 303731 | 79 |
| httpdate | 1.0.4 | 51665 | 0 |
| hyper | 1.13.1 | 821838 | 67 |
| hyper-util | 0.1.22 | 628543 | 16 |
| itoa | 1.0.19 | 51836 | 16 |
| log | 0.4.35 | 253554 | 8 |
| matchit | 0.8.4 | 160439 | 6 |
| memchr | 2.8.4 | 589946 | 340 |
| mime | 0.3.18 | 60612 | 1 |
| mio | 1.2.6 | 513957 | 165 |
| percent-encoding | 2.3.2 | 35549 | 5 |
| pin-project-lite | 0.2.19 | 254343 | 53 |
| proc-macro2 | 1.0.107 | 270290 | 6 |
| quote | 1.0.47 | 136867 | 0 |
| ryu | 1.0.23 | 183100 | 33 |
| serde | 1.0.230 | 558865 | 2 |
| serde_core | 1.0.230 | 389510 | 2 |
| serde_derive | 1.0.230 | 333355 | 0 |
| serde_json | 1.0.157 | 769716 | 20 |
| serde_path_to_error | 0.1.20 | 106364 | 0 |
| serde_urlencoded | 0.7.1 | 60092 | 0 |
| slab | 0.4.12 | 80407 | 9 |
| smallvec | 1.16.7 | 154295 | 86 |
| socket2 | 0.6.7 | 308788 | 252 |
| syn | 3.0.10 | 2365971 | 108 |
| sync_wrapper | 1.0.3 | 25475 | 4 |
| tokio | 1.54.2 | 5049825 | 1198 |
| tokio-macros | 2.7.2 | 65592 | 0 |
| tower | 0.5.3 | 495292 | 0 |
| tower-layer | 0.3.3 | 24147 | 0 |
| tower-service | 0.3.3 | 20445 | 0 |
| tracing | 0.1.45 | 504154 | 7 |
| tracing-core | 0.1.37 | 255795 | 33 |
| unicode-ident | 1.0.27 | 341607 | 2 |
| windows-link | 0.2.1 | 16203 | 0 |
| windows-sys | 0.61.2 | 18183413 | 12530 |
| zmij | 1.0.23 | 106139 | 70 |
| bandit | 1.16.0 | 419079 | n/a |
| bunt | 1.0.0 | 28011 | n/a |
| credo | 1.7.19 | 864860 | n/a |
| dialyxir | 1.4.9 | 156907 | n/a |
| erlex | 0.2.9 | 205451 | n/a |
| file_system | 1.1.1 | 65886 | n/a |
| hpax | 1.1.1 | 72587 | n/a |
| jason | 1.4.5 | 93046 | n/a |
| mime | 2.0.7 | 13570 | n/a |
| phoenix | 1.8.19 | 1677349 | n/a |
| phoenix_html | 4.4.0 | 67164 | n/a |
| phoenix_live_view | 1.2.18 | 3581835 | n/a |
| phoenix_pubsub | 2.4.1 | 111922 | n/a |
| phoenix_template | 1.1.0 | 23283 | n/a |
| plug | 1.21.0 | 491200 | n/a |
| plug_crypto | 2.2.1 | 37698 | n/a |
| sobelow | 0.20.0 | 832508 | n/a |
| telemetry | 1.4.3 | 57524 | n/a |
| thousand_island | 1.6.0 | 158204 | n/a |
| websock | 0.5.4 | 14141 | n/a |
| websock_adapter | 0.7.2 | 25187 | n/a |

Serde and serde_json provide a maintained JSON parser with a custom duplicate-key visitor. Axum handles HTTP, Tokio supplies timers and async IO, and futures-util drives finite SSE streams. Both `noka-core` and `noka-html` have zero third-party dependencies and enforce `#![forbid(unsafe_code)]`.

`wasm-bindgen` is intentionally not used because its proc-macro expansion generates `unsafe` code inside first-party crates, conflicting with `#![forbid(unsafe_code)]`. Instead, the browser uses the audited first-party JS bridge (`review.js` / `connect.js`) while `wasm32-unknown-unknown` compiles and verifies the portable Rust subset (`noka-core` + `noka-html` + `noka` wire decoder) with zero imports in V8.

Elixir minimal uses OTP JSON. Phoenix and LiveView supply routing, HEEx and stateful browser updates. Bandit serves HTTP and Jason supports Phoenix serialization. Credo checks style and complexity, Dialyxir checks inferred types and Sobelow reviews Phoenix code. Playwright runs only in the separate browser suite.

Browser-only packages measured in the Windows test installation include Playwright 1.66.1 (5,110,164 bytes plus 14,151,675 for playwright-core) for real keyboard and network checks, and axe-core 4.14.1 (3,437,349 bytes) for accessibility rules. No browser package is linked into either application.
