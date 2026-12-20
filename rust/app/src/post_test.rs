#![forbid(unsafe_code)]
use super::{Authorization, Host, receive};
use axum::{
    body::Bytes,
    extract::State,
    http::{HeaderMap, StatusCode},
};
use noka_core::events::{Event, Gate, Grant, Scope};
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicUsize, Ordering},
};
#[derive(Default)]
struct TestHost {
    calls: AtomicUsize,
    gate: Arc<Mutex<Gate>>,
}
impl Host for TestHost {
    fn authorize(&self, h: &HeaderMap, action: &str, object: &str) -> Option<Authorization> {
        if h.get("authorization")?.to_str().ok()? != "synthetic"
            || action != "inspect"
            || object != "count"
        {
            return None;
        }
        Some(Authorization {
            grant: Grant {
                scope: Scope {
                    principal: "alice".into(),
                    session: "local".into(),
                    tenant: "a".into(),
                    view: "review".into(),
                    object: object.into(),
                    permission: "read".into(),
                    action: action.into(),
                },
                sensitive: false,
                validate: |s| s == "read",
            },
            confirmed: false,
            revision: 3,
            gate: self.gate.clone(),
        })
    }
    fn dispatch(&self, _: &Event) {
        self.calls.fetch_add(1, Ordering::SeqCst);
    }
    fn audit(&self, _: &str, _: bool) {}
}
#[tokio::test]
async fn origin_auth_retry() {
    let host = Arc::new(TestHost::default());
    let mut h = HeaderMap::new();
    h.insert("content-type", "application/json".parse().unwrap());
    let request = |headers| {
        receive(
            State((host.clone(), "https://example.invalid".into())),
            headers,
            Bytes::from_static(
                br#"{"id":"once","rev":3,"object":"count","action":"inspect","input":"read"}"#,
            ),
        )
    };
    assert_eq!(request(h.clone()).await, StatusCode::FORBIDDEN);
    h.insert("origin", "https://example.invalid".parse().unwrap());
    assert_eq!(request(h.clone()).await, StatusCode::FORBIDDEN);
    h.insert("authorization", "synthetic".parse().unwrap());
    assert_eq!(request(h.clone()).await, StatusCode::NO_CONTENT);
    assert_eq!(request(h).await, StatusCode::NO_CONTENT);
    assert_eq!(host.calls.load(Ordering::SeqCst), 1);
}
#[tokio::test]
async fn reject_ambiguous_headers_and_conflicting_retries() {
    let host = Arc::new(TestHost::default());
    let mut headers = HeaderMap::new();
    let origin = "https://example.invalid";
    headers.insert("origin", origin.parse().unwrap());
    headers.insert("content-type", "application/json".parse().unwrap());
    headers.insert("authorization", "synthetic".parse().unwrap());
    let request =
        |h, body: String| receive(State((host.clone(), origin.into())), h, Bytes::from(body));
    let body = r#"{"id":"once","rev":3,"object":"count","action":"inspect","input":"read"}"#;
    for key in ["origin", "authorization", "content-type"] {
        let mut h = headers.clone();
        h.append(key, "other".parse().unwrap());
        assert_eq!(request(h, body.into()).await, StatusCode::FORBIDDEN);
    }
    for (field, other) in [
        ("count", "other"),
        ("inspect", "write"),
        ("read", "invalid"),
    ] {
        assert_eq!(
            request(headers.clone(), body.replace(field, other)).await,
            StatusCode::FORBIDDEN
        );
    }
    let stale = body.replace(":3", ":2");
    assert_eq!(
        request(headers.clone(), stale.clone()).await,
        StatusCode::CONFLICT
    );
    assert_eq!(
        request(headers.clone(), body.replace(":3", ":3,\"rev\":3")).await,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(host.calls.load(Ordering::SeqCst), 0);
    assert_eq!(
        request(headers.clone(), body.into()).await,
        StatusCode::NO_CONTENT
    );
    assert_eq!(request(headers, stale).await, StatusCode::FORBIDDEN);
    assert_eq!(host.calls.load(Ordering::SeqCst), 1);
}
