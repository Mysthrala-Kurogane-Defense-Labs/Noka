# Components in Protocol 1

All 15 components default to `state: "ready"`. Setting `state` to `"empty"`, `"loading"`, or `"error"` replaces the node's visible content with `<p role="status">…</p>` while preserving node identity and local interaction state. Ready lists and tables may contain zero rows. Protocol messages never supply HTML, CSS, scripts, URLs, or expressions.

| Type | Required fields | Optional fields | Accessibility and keyboard behavior |
|---|---|---|---|
| `stack` | `id`, `type`, `children` | `label`, `state` | Document-order vertical flow; optional `aria-label` when `label` is set. No focus trap. |
| `grid` | `id`, `type`, `children` | `label`, `state` | Responsive grid wrapping cleanly at 360 px; optional `aria-label`. |
| `tabs` | `id`, `type`, `children` | `label`, `state` | Native `<details id="tab-{child_id}">` disclosures titled by child `label` (fallback `id`). Tab to `<summary>`, Enter/Space toggles; expansion stored on the `tabs` node. |
| `heading` | `id`, `type`, `label` | `state` | Level-2 heading (`<h2>`) inside the host page. |
| `text` | `id`, `type`, `label` | `state` | Escaped paragraph (`<p>`). Supports long translations without overflow. |
| `metric` | `id`, `type`, `label`, `value` | `unit`, `state` | Label paired with `<output aria-live="polite">` and optional unit text. Updates without stealing focus. |
| `input` | `id`, `type`, `label`, `value` | `placeholder`, `filter_target`, `state` | Wrapped `<label>` + `<input>`. Preserves dirty draft, focus, and selection range/direction across updates and reconnects. |
| `select` | `id`, `type`, `label`, `items`, `value` | `filter_target`, `state` | Native `<select>`. Preserves dirty selection even if options change. |
| `checkbox` | `id`, `type`, `label`, `value` | `state` | Native checkbox (`Space` toggles). Dirty boolean preserved across updates. |
| `button` | `id`, `type`, `label` | `action`, `object`, `state` | Deny-by-default: renders `disabled` unless the host explicitly allowlists `action` (or `action:object`). Never triggers implicit writes. |
| `table` | `id`, `type`, `label`, and either `items` OR (`columns` + `rows`) | `state` | Captioned `<table>`. Multi-column mode renders `<thead ><th scope="col">…</th></thead>` inside a responsive scroll container. Filterable via `filter_target`. |
| `line` | `id`, `type`, `label`, `items` | `labels`, `unit`, `state` | Scaled integer-coordinate SVG polyline + points (`aria-hidden="true"`) paired with an accessible HTML `<table>` alternative (2 columns when `labels` are supplied). |
| `bar` | `id`, `type`, `label`, `items` | `labels`, `unit`, `state` | Signed bars anchored to the zero baseline (`aria-hidden="true"`) paired with the same accessible HTML `<table>` alternative. |
| `diff` | `id`, `type`, `label`, `items` | `state` | Heading (`<h3>`) + escaped `<pre>` block preserving literal delimiters. |
| `evidence` | `id`, `type`, `label`, `items` | `state` | Heading (`<h3>`) + list (`<ul>`). Filterable via `filter_target` or fallback GET `?filter=...` with no JS. |

## State transitions and host composition

- Native tests in both Rust (`rust/app/tests/states.rs`, `rust/app/tests/property.rs`) and Elixir (`elixir/test/states_test.exs`, `elixir/test/property_test.exs`) exercise `loading`, `empty`, `error`, and `ready` across all 15 types in offline HTML and Phoenix HEEx.
- `Session::compose` (Rust) and `Noka.compose/2` (Elixir) apply 1–128 ordinary frames atomically; any error leaves the prior tree, revision, retired IDs, and local drafts intact.
- Host styling attributes (`data-palette="jade"|"ember"`, `data-density="compact"`) live strictly on the trusted host wrapper (`design/tokens.css`), never inside wire frames.
