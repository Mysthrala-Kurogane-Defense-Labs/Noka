# Components in protocol 1

All components default to ready. Explicit empty, loading and error states replace content with a status message. Ready lists may contain zero rows. The model never supplies markup. Names are taken from the required label unless noted.

| Type | Interaction and accessibility check |
|---|---|
| stack | Read children in document order. No focus stop. |
| grid | Check reading order while columns wrap at 360 px. |
| tabs | Native disclosure sections named by child ID. Tab to summary, Enter or Space toggles. Multiple sections can remain open. |
| heading | Level two heading inside the host page. Check headings navigation. |
| text | Paragraph. Verify punctuation and long translations. |
| metric | Polite output with adjacent label. Verify updates without focus movement. |
| input | Wrapped label. Tab, edit, move caret and submit with Enter. |
| select | Native select. Check arrows and selected option. |
| checkbox | Native checkbox. Space toggles the checked default. |
| button | Disabled until a trusted host supplies an action. No automatic dispatch. |
| table | Single-column rows with caption in source order. |
| line | Numeric SVG with a captioned data table. SVG is hidden from assistive technology. |
| bar | Signed heights around zero, same table alternative. |
| diff | Preformatted lines with heading. Verify literal delimiters. |
| evidence | Heading and list. Search from the review form and reset with a link. |

The browser suite checks the synthetic review at 360, 768 and 1440 CSS pixels with and without scripts. The catalogue fixture exercises all 15 render paths. The catalogue test exercises disclosure keys, text editing, checkbox toggles, selection, disabled buttons, heading levels and table alternatives. Manual screen reader verification remains separate.

## State transitions

All 15 kinds support the same state sequence. The default ready state displays the component. Loading, empty and error replace its visible content with a status message while preserving its identity and local edits. Returning to ready restores the controls. Removal retires the identity and discards local interaction state. The native states tests exercise this sequence for each kind in Rust HTML, standalone Elixir HTML and HEEx.

The reconnect test selects a backward range inside an edited filter and checks the value, focus, selection bounds and direction after reconnection. The stream test also replaces nested controls with a loading status, restores them and then removes their identities.

## Composing a view

Use Rust Session::compose(Vec<Frame>) or Elixir Noka.compose(session, frames) to apply 1–128 ordinary frames as a transaction. The first rejection leaves the existing model, revision, retired IDs and local edits intact. Authenticate snapshots separately. Start a new view for structural changes that replace node types or parents. A visual editor can keep its own drafts for unchanged controls across these independent previews. Never treat a client draft as host authorization.

The native styles accept data-palette="jade" or "ember" and data-density="compact" on a trusted host wrapper. Protocol messages cannot set these attributes. Both renderers scale numeric series across the available range including zero, keep single readings visible, and expose an exact data table alongside the chart.
