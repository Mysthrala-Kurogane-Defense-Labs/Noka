#![forbid(unsafe_code)]
use axum::{
    Router,
    body::Bytes,
    extract::{DefaultBodyLimit, State},
    http::{HeaderMap, StatusCode},
    routing::post,
};
use noka_core::events::{Event, Gate, Grant};
use std::sync::{Arc, Mutex};

/// A host authenticates the request and resolves the submitted action and
/// object against its current policy. Never derive a grant from form data.
pub struct Authorization {
    pub grant: Grant,
    pub confirmed: bool,
    pub revision: i64,
    pub gate: Arc<Mutex<Gate>>,
}
pub trait Host: Send + Sync + 'static {
    fn authorize(&self, headers: &HeaderMap, action: &str, object: &str) -> Option<Authorization>;
    fn dispatch(&self, event: &Event);
    fn audit(&self, action: &str, dispatched: bool);
}
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Submission {
    id: String,
    action: String,
    object: String,
    rev: i64,
    input: String,
}
/// Mount behind a trusted host and TLS or use the loopback origin.
/// The host must serialize authorization with updates to its model.
pub fn router(host: Arc<dyn Host>, origin: String) -> Router {
    Router::new()
        .route("/event", post(receive))
        .layer(DefaultBodyLimit::max(4096))
        .with_state((host, origin))
}
async fn receive(
    State((host, origin)): State<(Arc<dyn Host>, String)>,
    headers: HeaderMap,
    body: Bytes,
) -> StatusCode {
    if headers.get("origin").and_then(|x| x.to_str().ok()) != Some(origin.as_str())
        || headers.get_all("origin").iter().count() != 1
        || headers.get_all("authorization").iter().count() > 1
        || headers.get_all("content-type").iter().count() != 1
        || headers
            .get("content-type")
            .is_none_or(|v| v != "application/json")
    {
        return StatusCode::FORBIDDEN;
    }
    let Ok(form) = serde_json::from_slice::<Submission>(&body) else {
        return StatusCode::BAD_REQUEST;
    };
    let Some(auth) = host.authorize(&headers, &form.action, &form.object) else {
        return StatusCode::FORBIDDEN;
    };
    if auth.grant.scope.action != form.action || auth.grant.scope.object != form.object {
        return StatusCode::FORBIDDEN;
    }
    let event = Event {
        scope: auth.grant.scope.clone(),
        revision: form.rev,
        input: form.input,
        id: form.id,
    };
    let Ok(mut gate) = auth.gate.lock() else {
        return StatusCode::SERVICE_UNAVAILABLE;
    };
    let result = gate.consume(
        Some(&auth.grant),
        event.clone(),
        auth.revision,
        auth.confirmed,
    );
    drop(gate);
    match result {
        Ok(fresh) => {
            if fresh {
                host.dispatch(&event);
            }
            host.audit(&form.action, fresh);
            StatusCode::NO_CONTENT
        }
        Err("E_REV") => StatusCode::CONFLICT,
        Err(_) => StatusCode::FORBIDDEN,
    }
}
#[cfg(test)]
#[path = "post_test.rs"]
mod tests;
