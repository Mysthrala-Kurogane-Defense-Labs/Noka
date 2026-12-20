# Hosting protocol 1

Allocate a distinct reducer, local state and replay ledger per principal, tenant, session and view. Authenticate the transport and reauthorize on every reconnect. The caller supplies recovery permission. Never read it from a frame. An E_REV above current + 1 requests a fresh authenticated snapshot. A stale or conflicting revision fails. A snapshot must retain the type and parent of surviving nodes and include all removed identities in retired. Discard local state on retirement. Acknowledge the exact pending event ID before clearing a dirty value. Reset is explicit.

Consume one frame at a time. Never queue more than 128. Close the stream on E_LIMIT. In Rust, check Stream::finish after EOF. In Elixir, call Noka.Wire.finish/1. Neither parser renders a partial frame. Stable errors expose no submitted input. A synchronous callback supplies backpressure. Hosts using asynchronous adapters must enforce their own queue, concurrency and idle limits.

## Events

The read-only example has no write route. In an authenticated Axum application mount noka::post::router with the exact origin and a Host implementation. POST /event accepts application/json with exactly id, action, object, rev and input. Only the authenticated host resolves a grant. Supply a session-specific shared gate, a current revision and trusted confirmation. Validate Host at the edge. Bind the object to its tenant and view. Serialize model writes with policy decisions and recheck revision transactionally before committing downstream effects. Record only opaque action and outcome. Never log inputs. A reserved ID is consumed even if the host handler fails. Retry acknowledgement means accepted for dispatch, not successful external execution.

Elixir hosts start Noka.Owner under a DynamicSupervisor with max_children, a finite idle timeout and a binding map with string keys principal, tenant, session and view. Pass trusted grants to the owner, invoke a handler only on :dispatch and suppress :retry. The gate is in-memory. On owner loss revoke the session, reauthenticate and reconcile from a trusted snapshot. Handlers needing crash-safe delivery must persist idempotency records.

Do not expose either demo on a public listener. Messages are data. Labels and items are escaped even if they look like code or addresses. No message can choose an endpoint, stylesheet, callback, filesystem path or command.

Use noka_core::pool::Pool with a monotonic seconds clock. Open only after authentication, resume with the complete identity, and revoke on logout. Call expire during idle maintenance. Noka.Sessions supplies the bounded OTP supervisor with open and close operations. Its default capacity is 128 owners.

## Read-only browser updates

The review uses the input named `filter` to search evidence. Submitting the GET form renders the final revision on both servers. Rust sends JSON-encoded, server-rendered forms over same-origin SSE. Only the trusted renderer produces markup. Never substitute user-provided HTML. The browser restores local edits, disclosure state and text selection by stable ID. A reconnect uses Last-Event-ID and a completed stream returns HTTP 204. This presentation stream is separate from the protocol 1 NDJSON input.

In HEEx use `<Noka.Tree.render node={@model.root} model={@model} query={@filter} />` inside a form with a stable ID. Pass only a validated model. LiveView handles escaping and diffs. The synthetic review can replay its fixed stream up to a bounded reconnect revision. A real host must authenticate before selecting a session or resuming its stream.

A host must have initialized the view before dispatch. Revision zero cannot authorize an event. Reject ambiguous authorization headers and check every scope field, input and confirmation again on retries. The HTTP adapter tests verify that rejected submissions do not invoke the host callback. The OTP tests exercise a bound owner and deny changed identities even when a supplied grant and event agree with each other.
