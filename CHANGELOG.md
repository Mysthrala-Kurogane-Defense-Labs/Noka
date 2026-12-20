# Changelog

## Unreleased

The original 1.0.0 tag was withdrawn. Live updates now reconcile nested controls and restore retained edits. Both stacks enforce ordered snapshot replay, strict recovery and protocol limits. Rust callers constructing Change::Snapshot should now supply a vector of retired IDs in wire order. Duplicate IDs remain invalid.

## 1.0.0 candidate

Protocol 1 candidate with independent Rust and Elixir reducers, NDJSON replay, HTML components, synthetic SSE and LiveView reviews, scoped event gates, portable Rust checks and distribution tooling. The first target set covers Linux and Windows x86_64 plus a portable WASM subset. ARM and macOS are outside this release cycle.

## Migration policy

The wire version is independent of library versions. Reject unknown versions. Breaking field, type, default or identity changes require a new protocol number and paired migration fixtures. Roll out readers before writers, reauthorize, then initialize the new view from a translated snapshot. Preserve retired IDs. Never silently reinterpret buffered messages across versions.
