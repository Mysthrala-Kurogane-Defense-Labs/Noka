#![forbid(unsafe_code)]
use axum::{
    Router,
    extract::{Query, Request},
    http::{HeaderMap, StatusCode},
    middleware::{self, Next},
    response::{Html, IntoResponse, Response, Sse, sse::Event},
    routing::get,
};
use noka_core::Session;
use std::{collections::BTreeMap, convert::Infallible, time::Duration};
const DATA: &str = include_str!("../../../examples/review.ndjson");
async fn guard(req: Request, next: Next) -> Response {
    let headers = req.headers();
    if headers.get_all("host").iter().count() != 1
        || headers.get_all("origin").iter().count() > 1
        || headers.get_all("sec-fetch-site").iter().count() > 1
        || headers.get("host").and_then(|v| v.to_str().ok()) != Some("127.0.0.1:4141")
        || headers
            .get("origin")
            .is_some_and(|v| v != "http://127.0.0.1:4141")
        || headers
            .get("sec-fetch-site")
            .is_some_and(|v| v != "same-origin" && v != "none")
    {
        return StatusCode::FORBIDDEN.into_response();
    }
    let mut res = next.run(req).await;
    res.headers_mut().insert(
        "content-security-policy",
        axum::http::HeaderValue::from_static(
            "default-src 'self'; frame-ancestors 'none'; base-uri 'none'; form-action 'self'",
        ),
    );
    res
}
fn demo(count: usize) -> Result<Session, StatusCode> {
    let mut s = Session::default();
    for line in DATA.lines().take(count) {
        crate::decode(line.as_bytes())
            .and_then(|f| s.apply(f, false))
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    }
    Ok(s)
}
async fn index(Query(params): Query<BTreeMap<String, String>>) -> Result<Html<String>, StatusCode> {
    let q = params.get("filter").map_or("", String::as_str);
    if q.len() > 1024 {
        return Err(StatusCode::PAYLOAD_TOO_LARGE);
    }
    let total = DATA.lines().count();
    let rev = if params.is_empty() { 1 } else { total };
    let body = crate::html::render(&demo(rev)?, q);
    Ok(Html(format!(
        "<!doctype html><html lang='en'><meta charset='utf-8'><meta name='viewport' content='width=device-width,initial-scale=1'><title>Noka review</title><link rel='stylesheet' href='/tokens.css'><script defer src='/review.js'></script><main data-rev='{rev}' data-total='{total}'><h1>Noka · synthetic review</h1>{body}</main></html>"
    )))
}
async fn events(headers: HeaderMap) -> Response {
    static LIMIT: tokio::sync::Semaphore = tokio::sync::Semaphore::const_new(128);
    let total = DATA.lines().count();
    let last = match headers.get("last-event-id") {
        None => 1,
        Some(value) => match value.to_str().ok().and_then(|v| v.parse::<usize>().ok()) {
            Some(n) if (1..=total).contains(&n) => n,
            _ => return StatusCode::BAD_REQUEST.into_response(),
        },
    };
    if last == total {
        return StatusCode::NO_CONTENT.into_response();
    }

    let Ok(permit) = LIMIT.try_acquire() else {
        return StatusCode::TOO_MANY_REQUESTS.into_response();
    };
    Sse::new(futures_util::stream::unfold(
        (last + 1, permit),
        move |(rev, permit)| async move {
            if rev > total {
                return None;
            }
            tokio::time::sleep(Duration::from_secs(2)).await;
            let session = demo(rev).ok()?;
            let data = crate::html::render(&session, "");
            Some((
                Ok::<_, Infallible>(Event::default().id(rev.to_string()).json_data(data).ok()?),
                (rev + 1, permit),
            ))
        },
    ))
    .into_response()
}
/// Start a read-only loopback demonstration.
/// # Errors
/// Returns an error when the runtime or socket fails.
pub fn serve() -> noka_core::Result<()> {
    tokio::runtime::Runtime::new()
        .map_err(|_| "E_RUNTIME")?
        .block_on(listen())
}
async fn listen() -> noka_core::Result<()> {
    let app = Router::new()
        .route("/", get(index))
        .route("/events", get(events))
        .route(
            "/tokens.css",
            get(|| async {
                (
                    [("content-type", "text/css")],
                    include_str!("../../../design/tokens.css"),
                )
            }),
        )
        .route(
            "/review.js",
            get(|| async {
                (
                    [("content-type", "text/javascript")],
                    include_str!("review.js"),
                )
            }),
        )
        .layer(middleware::from_fn(guard));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:4141")
        .await
        .map_err(|_| "E_BIND")?;
    axum::serve(listener, app).await.map_err(|_| "E_IO")
}
