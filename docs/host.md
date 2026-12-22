# Hosting Protocol 1

Allocate an isolated reducer, local state store, and event replay gate per `(principal, tenant, session, view)`. Authenticate the transport and reauthorize on every reconnect. Only trusted host code sets `recovery: true` when applying a `snapshot` frame; never read recovery permission from wire input.

## Embedding in Rust

- **Pure core (`noka-core`)**: zero third-party dependencies. Use `noka_core::pool::Pool` with a monotonic clock to bound session capacity and idle lifetimes, `Session::apply` / `Session::compose` for frames, and `Gate::consume` for one-time action events.
- **Pure HTML (`noka-html`)**: zero third-party dependencies. Call `noka_html::render_fragment(&session, &options)` to embed clean HTML inside any host layout, passing `options.allowed_actions` explicitly (empty by default = all buttons disabled). Use `noka_html::render(&session, query)` when wrapping in a no-JS GET fallback form.
- **Reusable Axum integration (`noka::web` + `noka::post`)**:
  - Create a `noka::web::Hub::new(options)`, feed validated frames via `hub.apply(frame, recovery)`, and mount `noka::web::router(hub, Config::loopback(port, title))` for SSR HTML, SSE with `Last-Event-ID` resumption, CSP headers, and `Host`/`Origin`/`Sec-Fetch-Site` enforcement.
  - Mount `noka::post::router(host, origin)` for authenticated bidirectional `POST /event` dispatch backed by `Gate::consume`.
  - Use `--features industrial` to compile out interactive studio routes for read-only deployments.

## Embedding in Elixir / OTP

- **Pure OTP (`Noka`, `Noka.Wire`, `Noka.HTML`, `Noka.Gate`, `Noka.Owner`, `Noka.Sessions`)**: usable without Phoenix. Start `Noka.Sessions` (`DynamicSupervisor` with bounded `limit`) in your supervision tree, open per-session `Noka.Owner` processes with finite `:idle` timeouts and string-keyed `binding` maps (`principal`, `tenant`, `session`, `view`), and call `Noka.HTML.render_fragment/2` with explicit `allowed_actions: MapSet.new([...])`.
- **Phoenix LiveView (`Noka.Tree`, `Noka.Server`)**: render any validated `%Noka{}` inside HEEx via `<Noka.Tree.render node={@model.root} model={@model} query={@filter} allowed_actions={@allowed_actions} />`. LiveView handles HEEx escaping, DOM diffing, and WebSocket event dispatch; `Noka.StudioLive` demonstrates wiring `Noka.Sessions` + `Noka.Owner` + `Noka.Gate` directly into LiveView.

## Security and transport boundaries

- Consume frames synchronously with backpressure. Close or reject on `E_LIMIT` (max 64 KiB/frame, 128 queued frames). Always call `Stream::finish` (Rust) or `Noka.Wire.finish/1` (Elixir) on EOF.
- Bind every action grant to `principal`, `tenant`, `session`, `view`, `object`, `permission`, and opaque `action`. Require explicit confirmation for sensitive operations, enforce expected revision, and deduplicate retries before invoking side effects.
- Local loopback mode validates `Host`, `Origin`, and `Sec-Fetch-Site`, emits strict `Content-Security-Policy` (`default-src 'self'; frame-ancestors 'none'; base-uri 'none'`), and never stores secrets in browser state.
- Never expose demo listeners directly to untrusted networks without TLS and edge authentication.
