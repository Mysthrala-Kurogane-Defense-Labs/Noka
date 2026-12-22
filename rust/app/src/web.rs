#![forbid(unsafe_code)]
use axum::{
    Router,
    extract::{Query, Request, State},
    http::{HeaderMap, HeaderValue, StatusCode},
    middleware::{self, Next},
    response::{Html, IntoResponse, Response, Sse, sse::Event},
    routing::get,
};
use noka_core::{Frame, Result as NokaResult, Session};
use noka_html::Options;
use std::{
    collections::BTreeMap,
    convert::Infallible,
    sync::{Arc, Mutex},
    time::Duration,
};
use tokio::sync::broadcast;

const DATA: &str = include_str!("../../../examples/review.ndjson");

/// Live validated view state broadcast to SSE subscribers.
#[derive(Clone, Debug)]
pub struct Update {
    pub rev: i64,
    pub html: String,
}

struct HubInner {
    session: Session,
    history: Vec<Update>,
    tx: broadcast::Sender<Update>,
}

/// Reusable live-view hub that validates frames through `Session` and
/// broadcasts escaped HTML updates over SSE with bounded history for resumption.
#[derive(Clone)]
pub struct Hub {
    inner: Arc<Mutex<HubInner>>,
    options: Options<'static>,
}

impl Hub {
    #[must_use]
    pub fn new(options: Options<'static>) -> Self {
        let (tx, _) = broadcast::channel(128);
        Self {
            inner: Arc::new(Mutex::new(HubInner {
                session: Session::default(),
                history: Vec::new(),
                tx,
            })),
            options,
        }
    }

    /// Apply a frame atomically and notify connected subscribers.
    /// # Errors
    /// Returns the protocol error without mutating state.
    pub fn apply(&self, frame: Frame, recovery: bool) -> NokaResult<i64> {
        let mut guard = self.inner.lock().map_err(|_| "E_LIMIT")?;
        let before = guard.session.rev();
        let rev = guard.session.apply(frame, recovery)?;
        if rev != before {
            let html = noka_html::render_with(&guard.session, &self.options);
            let update = Update { rev, html };
            guard.history.push(update.clone());
            if guard.history.len() > 128 {
                guard.history.remove(0);
            }
            let _ = guard.tx.send(update);
        }
        Ok(rev)
    }

    /// Render the current session for an SSR response with an optional query.
    /// # Errors
    /// Returns `E_LIMIT` if the lock is poisoned.
    pub fn render(&self, query: &str) -> NokaResult<(i64, String)> {
        let guard = self.inner.lock().map_err(|_| "E_LIMIT")?;
        let mut opts = self.options.clone();
        opts.query = query;
        Ok((
            guard.session.rev(),
            noka_html::render_with(&guard.session, &opts),
        ))
    }

    /// Subscribe to future updates and fetch any cached revisions after `after_rev`.
    /// # Errors
    /// Returns `E_LIMIT` if the lock is poisoned.
    pub fn subscribe(
        &self,
        after_rev: i64,
    ) -> NokaResult<(Vec<Update>, broadcast::Receiver<Update>)> {
        let guard = self.inner.lock().map_err(|_| "E_LIMIT")?;
        let backlog = guard
            .history
            .iter()
            .filter(|u| u.rev > after_rev)
            .cloned()
            .collect();
        Ok((backlog, guard.tx.subscribe()))
    }
}

/// Configuration for mounting a reusable Noka read-only Axum router.
#[derive(Clone)]
pub struct Config {
    pub host: String,
    pub origin: String,
    pub title: String,
}

impl Config {
    #[must_use]
    pub fn loopback(port: u16, title: &str) -> Self {
        Self {
            host: format!("127.0.0.1:{port}"),
            origin: format!("http://127.0.0.1:{port}"),
            title: title.to_owned(),
        }
    }
}

/// Build a reusable Axum router serving SSR HTML, SSE updates, and local assets
/// for any host-driven `Hub`.
pub fn router(hub: Hub, config: Config) -> Router {
    let guard_cfg = config.clone();
    Router::new()
        .route("/", get(hub_index))
        .route("/events", get(hub_events))
        .route("/tokens.css", get(tokens_css))
        .route("/review.js", get(review_js))
        .with_state((hub, config))
        .layer(middleware::from_fn(move |req, next| {
            let host = guard_cfg.host.clone();
            let origin = guard_cfg.origin.clone();
            async move { guard_origin(req, next, &host, &origin).await }
        }))
}

async fn hub_index(
    State((hub, config)): State<(Hub, Config)>,
    Query(params): Query<BTreeMap<String, String>>,
) -> Result<Html<String>, StatusCode> {
    let q = params.get("filter").map_or("", String::as_str);
    if q.len() > 1024 {
        return Err(StatusCode::PAYLOAD_TOO_LARGE);
    }
    let (rev, body) = hub
        .render(q)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Html(page_shell(&config.title, rev, 0, &body, false)))
}

async fn hub_events(State((hub, _)): State<(Hub, Config)>, headers: HeaderMap) -> Response {
    static LIMIT: tokio::sync::Semaphore = tokio::sync::Semaphore::const_new(128);
    let last = match headers.get("last-event-id") {
        None => 0,
        Some(v) => match v.to_str().ok().and_then(|s| s.parse::<i64>().ok()) {
            Some(n) if n >= 0 => n,
            _ => return StatusCode::BAD_REQUEST.into_response(),
        },
    };
    let Ok(permit) = LIMIT.try_acquire() else {
        return StatusCode::TOO_MANY_REQUESTS.into_response();
    };
    let Ok((backlog, rx)) = hub.subscribe(last) else {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    };
    let queue = std::collections::VecDeque::from(backlog);
    Sse::new(futures_util::stream::unfold(
        (queue, rx, permit),
        move |(mut queue, mut rx, permit)| async move {
            if let Some(item) = queue.pop_front() {
                let ev = Event::default()
                    .id(item.rev.to_string())
                    .json_data(item.html)
                    .ok()?;
                return Some((Ok::<_, Infallible>(ev), (queue, rx, permit)));
            }
            loop {
                match rx.recv().await {
                    Ok(item) => {
                        let ev = Event::default()
                            .id(item.rev.to_string())
                            .json_data(item.html)
                            .ok()?;
                        return Some((Ok::<_, Infallible>(ev), (queue, rx, permit)));
                    }
                    Err(broadcast::error::RecvError::Lagged(_)) => {}
                    Err(broadcast::error::RecvError::Closed) => return None,
                }
            }
        },
    ))
    .into_response()
}

pub(crate) async fn guard_origin(
    req: Request,
    next: Next,
    expected_host: &str,
    expected_origin: &str,
) -> Response {
    let headers = req.headers();
    if headers.get_all("host").iter().count() != 1
        || headers.get_all("origin").iter().count() > 1
        || headers.get_all("sec-fetch-site").iter().count() > 1
        || headers.get("host").and_then(|v| v.to_str().ok()) != Some(expected_host)
        || headers.get("origin").is_some_and(|v| v != expected_origin)
        || headers
            .get("sec-fetch-site")
            .is_some_and(|v| v != "same-origin" && v != "none")
    {
        return StatusCode::FORBIDDEN.into_response();
    }
    let mut res = next.run(req).await;
    res.headers_mut().insert(
        "content-security-policy",
        HeaderValue::from_static(
            "default-src 'self'; frame-ancestors 'none'; base-uri 'none'; form-action 'self'",
        ),
    );
    res.headers_mut().insert(
        "x-content-type-options",
        HeaderValue::from_static("nosniff"),
    );
    res
}

async fn tokens_css() -> ([(&'static str, &'static str); 1], &'static str) {
    (
        [("content-type", "text/css; charset=utf-8")],
        include_str!("../../../design/tokens.css"),
    )
}

async fn review_js() -> ([(&'static str, &'static str); 1], &'static str) {
    (
        [("content-type", "text/javascript; charset=utf-8")],
        include_str!("review.js"),
    )
}

fn page_shell(title: &str, rev: i64, total: usize, body: &str, studio_link: bool) -> String {
    let nav = if studio_link {
        "<nav class='top-nav' aria-label='Views'><a href='/' aria-current='page'>OT Review</a><a href='/studio'>Interactive Studio</a></nav>"
    } else {
        ""
    };
    let total_attr = if total > 0 {
        format!(" data-total='{total}'")
    } else {
        String::new()
    };
    format!(
        "<!doctype html><html lang='en'><head><meta charset='utf-8'><meta name='viewport' content='width=device-width,initial-scale=1'><title>{title}</title><link rel='stylesheet' href='/tokens.css'><script defer src='/review.js'></script></head><body><main data-rev='{rev}'{total_attr}><header class='page-head'><h1>{title}</h1>{nav}</header>{body}</main></body></html>"
    )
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

async fn demo_index(
    Query(params): Query<BTreeMap<String, String>>,
) -> Result<Html<String>, StatusCode> {
    let q = params.get("filter").map_or("", String::as_str);
    if q.len() > 1024 {
        return Err(StatusCode::PAYLOAD_TOO_LARGE);
    }
    let total = DATA.lines().count();
    let rev = if params.is_empty() { 1 } else { total };
    let body = crate::html::render(&demo(rev)?, q);
    let has_studio = cfg!(all(feature = "studio", not(feature = "industrial")));
    Ok(Html(page_shell(
        "Noka · synthetic review",
        i64::try_from(rev).unwrap_or(1),
        total,
        &body,
        has_studio,
    )))
}

async fn demo_events(headers: HeaderMap) -> Response {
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

/// Start the loopback demonstration server (and native Studio when built with `--features studio`).
/// # Errors
/// Returns an error when the runtime or socket fails.
pub fn serve() -> noka_core::Result<()> {
    tokio::runtime::Runtime::new()
        .map_err(|_| "E_RUNTIME")?
        .block_on(listen())
}

async fn listen() -> noka_core::Result<()> {
    let mut app = Router::new()
        .route("/", get(demo_index))
        .route("/events", get(demo_events))
        .route("/tokens.css", get(tokens_css))
        .route("/review.js", get(review_js));

    #[cfg(all(feature = "studio", not(feature = "industrial")))]
    {
        app = app.merge(crate::studio::router());
    }

    let app = app.layer(middleware::from_fn(|req, next| async {
        guard_origin(req, next, "127.0.0.1:4141", "http://127.0.0.1:4141").await
    }));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:4141")
        .await
        .map_err(|_| "E_BIND")?;
    axum::serve(listener, app).await.map_err(|_| "E_IO")
}
