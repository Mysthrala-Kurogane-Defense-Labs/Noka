#![forbid(unsafe_code)]
use axum::{
    Json, Router,
    body::Bytes,
    extract::{DefaultBodyLimit, State},
    http::{HeaderMap, StatusCode},
    response::Html,
    routing::{get, post},
};
use noka_core::{
    Change, Frame, Map, Session, Value,
    events::{Event, Grant, Scope},
    pool::{Identity, Pool},
};
use noka_html::Options;
use serde::{Deserialize, Serialize};
use std::{
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering},
    },
    time::{SystemTime, UNIX_EPOCH},
};

const STUDIO_ACTIONS: &[(&str, bool)] = &[
    ("ack_alert", true),
    ("increment_metric", false),
    ("sample_reading", false),
    ("toggle_state", false),
    ("submit_request", true),
];

struct StudioState {
    pool: Pool,
    counter: AtomicU64,
    audit: Vec<AuditEntry>,
}

#[derive(Clone, Serialize)]
struct AuditEntry {
    seq: u64,
    kind: String,
    code: String,
    rev: i64,
    detail: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NewSessionReq {
    template: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FrameReq {
    sid: String,
    ndjson: String,
    #[serde(default)]
    recovery: bool,
    #[serde(default)]
    atomic: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct EventReq {
    sid: String,
    id: String,
    action: String,
    object: String,
    rev: i64,
    input: String,
    confirmed: bool,
}

#[derive(Serialize)]
struct StudioResponse {
    sid: String,
    rev: i64,
    view: String,
    html: String,
    root: serde_json::Value,
    live: Vec<String>,
    retired: Vec<String>,
    results: Vec<FrameOutcome>,
    audit: Vec<AuditEntry>,
}

#[derive(Serialize)]
struct FrameOutcome {
    rev: i64,
    status: String,
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(1, |d| d.as_secs().max(1))
}

fn identity(sid: &str) -> Identity {
    Identity {
        principal: "studio_operator".into(),
        tenant: "synthetic".into(),
        session: sid.to_owned(),
        view: "studio".into(),
    }
}

fn allowed_options() -> Options<'static> {
    let mut opts = Options::fragment("");
    opts.allowed_actions = STUDIO_ACTIONS.iter().map(|(a, _)| (*a).into()).collect();
    opts
}

fn template_frames(name: &str) -> &'static str {
    match name {
        "ops" => {
            concat!(
                r#"{"v":1,"view":"studio","rev":1,"op":"init","root":{"id":"root","type":"stack","label":"Operations dashboard","children":[{"id":"head","type":"heading","label":"Substation 04 · Live Operations"},{"id":"sub","type":"text","label":"Interactive Noka session backed by Rust core, real Gate events and incremental NDJSON frames."},{"id":"kpis","type":"grid","label":"Key indicators","children":[{"id":"load","type":"metric","label":"Active load","value":84,"unit":"MW"},{"id":"alerts","type":"metric","label":"Open alerts","value":3,"unit":"items"},{"id":"uptime","type":"metric","label":"Availability","value":99,"unit":"%"}]},{"id":"controls","type":"grid","label":"Host actions","children":[{"id":"btn_sample","type":"button","label":"Sample live reading","action":"sample_reading","object":"trend"},{"id":"btn_inc","type":"button","label":"Increment load (+1)","action":"increment_metric","object":"load"},{"id":"btn_ack","type":"button","label":"Acknowledge alert (sensitive)","action":"ack_alert","object":"alerts"}]},{"id":"trend","type":"bar","label":"Hourly load","unit":"MW","labels":["06h","07h","08h","09h","10h","11h"],"items":[62,71,78,81,79,84]},{"id":"filter","type":"input","label":"Filter telemetry","value":"","placeholder":"Search unit or status","filter_target":"telemetry"},{"id":"telemetry","type":"table","label":"Feeder telemetry","columns":["Feeder","Load","Voltage","State"],"rows":[["FD-01","28 MW","13.8 kV","Nominal"],["FD-02","31 MW","13.7 kV","Warning"],["FD-03","25 MW","13.8 kV","Nominal"]]}]}}"#,
                "\n"
            )
        }
        "workflow" => {
            concat!(
                r#"{"v":1,"view":"studio","rev":1,"op":"init","root":{"id":"root","type":"stack","label":"Approval workflow","children":[{"id":"head","type":"heading","label":"Maintenance Access Request"},{"id":"sub","type":"text","label":"Sensitive actions require explicit confirmation and one-time event IDs enforced by Noka Gate."},{"id":"form_grid","type":"grid","label":"Request details","children":[{"id":"operator","type":"input","label":"Operator name","value":"","placeholder":"Enter operator name"},{"id":"zone","type":"select","label":"Target zone","items":["Zone A · Turbine","Zone B · Cooling","Zone C · Switchgear"],"value":"Zone A · Turbine"},{"id":"safety","type":"checkbox","label":"Lockout checklist verified","value":false}]},{"id":"actions","type":"grid","label":"Actions","children":[{"id":"btn_submit","type":"button","label":"Record synthetic approval (sensitive)","action":"submit_request","object":"log_table"},{"id":"btn_toggle","type":"button","label":"Toggle log loading state","action":"toggle_state","object":"log_table"}]},{"id":"log_table","type":"table","label":"Recorded approvals","columns":["Event","Summary","Result"],"rows":[["INIT","Synthetic session opened","Ready"]]},{"id":"diff_box","type":"diff","label":"Proposed policy change","items":["- mode: passive_observation","+ mode: verified_maintenance_window"]}]}}"#,
                "\n"
            )
        }
        "catalogue" => {
            concat!(
                r#"{"v":1,"view":"studio","rev":1,"op":"init","root":{"id":"root","type":"stack","label":"Full 15-component catalogue","children":[{"id":"head","type":"heading","label":"Complete Protocol 1 Catalogue"},{"id":"intro","type":"text","label":"All 15 component types rendered natively by Noka with zero third-party browser dependencies."},{"id":"tabs","type":"tabs","label":"Component groups","children":[{"id":"tab_metrics","type":"grid","label":"Metrics & Charts","children":[{"id":"m_one","type":"metric","label":"Throughput","value":1240,"unit":"ops/s"},{"id":"m_two","type":"metric","label":"Error rate","value":0,"unit":"ppm"},{"id":"c_line","type":"line","label":"Latency trend","unit":"us","labels":["P1","P2","P3","P4"],"items":[14,19,16,12]},{"id":"c_bar","type":"bar","label":"Signed delta","unit":"dB","labels":["A","B","C","D"],"items":[-8,0,6,11]}]},{"id":"tab_inputs","type":"grid","label":"Inputs & Controls","children":[{"id":"f_input","type":"input","label":"Search filter","value":"","placeholder":"Type to filter evidence","filter_target":"ev_list"},{"id":"f_select","type":"select","label":"Priority","items":["Low","Normal","High"],"value":"Normal"},{"id":"f_check","type":"checkbox","label":"Retain draft across updates","value":true},{"id":"f_btn","type":"button","label":"Authorized action","action":"increment_metric","object":"m_one"},{"id":"f_disabled","type":"button","label":"Unbound button (denied by default)"}]},{"id":"tab_data","type":"stack","label":"Tables, Diff & Evidence","children":[{"id":"tbl","type":"table","label":"Multi-column table","columns":["Component","Status","A11y"],"rows":[["table","Ready","Caption + scope=col"],["line / bar","Ready","SVG + data table"],["tabs","Ready","Native disclosure"]]},{"id":"df","type":"diff","label":"Protocol diff","items":["- rev 1: pending=3","+ rev 2: pending=2"]},{"id":"ev_list","type":"evidence","label":"Evidence list","items":["EV-01 · Pump A · nominal","EV-02 · Valve B · reviewed","EV-03 · Sensor C · calibrated"]}]}]}]}}"#,
                "\n"
            )
        }
        _ => {
            concat!(
                r#"{"v":1,"view":"studio","rev":1,"op":"init","root":{"id":"root","type":"stack","label":"OT evidence review","children":[{"id":"title","type":"heading","label":"Station 07 · Evidence review"},{"id":"kpis","type":"grid","label":"Station summary","children":[{"id":"count","type":"metric","label":"Pending review","value":3,"unit":"items"},{"id":"pressure","type":"metric","label":"Mean pressure","value":43,"unit":"kPa"},{"id":"sensors","type":"metric","label":"Active sensors","value":4,"unit":"online"}]},{"id":"filter","type":"input","label":"Filter evidence","value":"","placeholder":"Search records (e.g. pump, valve)","filter_target":"records"},{"id":"records","type":"evidence","label":"Source records","items":["EV-01 · Pump A · bearing vibration 4.2 mm/s","EV-02 · Valve B · stem travel 68%","EV-03 · Pump C · discharge pressure 53 kPa"]},{"id":"trend","type":"line","label":"Line pressure trend","unit":"kPa","labels":["08:00","08:15","08:30","08:45","09:00"],"items":[32,45,39,48,53]},{"id":"telemetry","type":"table","label":"Traceable source telemetry","columns":["Record","Asset","Reading","Status"],"rows":[["EV-01","Pump A","4.2 mm/s","Open"],["EV-02","Valve B","68% travel","In review"],["EV-03","Pump C","53 kPa","Open"]]},{"id":"actions","type":"grid","label":"Review actions","children":[{"id":"btn_ack","type":"button","label":"Acknowledge EV-02 (sensitive)","action":"ack_alert","object":"count"},{"id":"btn_sample","type":"button","label":"Add pressure sample","action":"sample_reading","object":"trend"}]}]}}"#,
                "\n"
            )
        }
    }
}

fn build_response(
    sid: String,
    session: &Session,
    results: Vec<FrameOutcome>,
    audit: &[AuditEntry],
) -> StudioResponse {
    let opts = allowed_options();
    let html = noka_html::render_fragment(session, &opts);
    let root = if session.rev() > 0 {
        crate::json(&Value::Object(session.root().clone()))
    } else {
        serde_json::Value::Null
    };
    let mut live: Vec<String> = session.live_ids().map(ToOwned::to_owned).collect();
    live.sort();
    let mut retired: Vec<String> = session.retired_ids().map(ToOwned::to_owned).collect();
    retired.sort();
    StudioResponse {
        sid,
        rev: session.rev(),
        view: session.view().unwrap_or("studio").to_owned(),
        html,
        root,
        live,
        retired,
        results,
        audit: audit.iter().rev().take(24).cloned().collect(),
    }
}

fn record_audit(state: &mut StudioState, kind: &str, code: &str, rev: i64, detail: &str) {
    let seq = state.counter.fetch_add(1, Ordering::Relaxed) + 1;
    state.audit.push(AuditEntry {
        seq,
        kind: kind.to_owned(),
        code: code.to_owned(),
        rev,
        detail: detail.to_owned(),
    });
    if state.audit.len() > 64 {
        state.audit.remove(0);
    }
}

fn find_node<'a>(node: &'a Map, id: &str) -> Option<&'a Map> {
    if node.get("id") == Some(&Value::Text(id.to_owned())) {
        return Some(node);
    }
    if let Some(Value::List(children)) = node.get("children") {
        for child in children {
            if let Value::Object(m) = child
                && let Some(found) = find_node(m, id)
            {
                return Some(found);
            }
        }
    }
    None
}

fn apply_action_mutation(
    session: &mut Session,
    action: &str,
    object: &str,
    input: &str,
) -> Option<i64> {
    let next_rev = session.rev() + 1;
    let view = session.view()?.to_owned();
    let target = find_node(session.root(), object)?.clone();
    let kind = match target.get("type") {
        Some(Value::Text(t)) => t.as_str(),
        _ => return None,
    };
    let props: Map = match (action, kind) {
        ("ack_alert", "metric") => {
            let cur = match target.get("value") {
                Some(Value::Number(n)) => *n,
                _ => 0,
            };
            Map::from([("value".into(), Value::Number((cur - 1).max(0)))])
        }
        ("increment_metric", "metric") => {
            let cur = match target.get("value") {
                Some(Value::Number(n)) => *n,
                _ => 0,
            };
            Map::from([("value".into(), Value::Number(cur.saturating_add(1)))])
        }
        ("sample_reading", "line" | "bar") => {
            let mut items = match target.get("items") {
                Some(Value::List(xs)) => xs.clone(),
                _ => Vec::new(),
            };
            let last = items
                .last()
                .and_then(|v| {
                    if let Value::Number(n) = v {
                        Some(*n)
                    } else {
                        None
                    }
                })
                .unwrap_or(40);
            let delta = if next_rev % 2 == 0 { 5 } else { -3 };
            items.push(Value::Number((last + delta).clamp(0, 999)));
            if items.len() > 12 {
                items.remove(0);
            }
            let mut m = Map::from([("items".into(), Value::List(items))]);
            if let Some(Value::List(mut labels)) = target.get("labels").cloned() {
                labels.push(Value::Text(format!("R{next_rev}")));
                if labels.len() > 12 {
                    labels.remove(0);
                }
                m.insert("labels".into(), Value::List(labels));
            }
            m
        }
        ("toggle_state", _) => {
            let cur = match target.get("state") {
                Some(Value::Text(s)) => s.as_str(),
                _ => "ready",
            };
            let next_state = if cur == "ready" { "loading" } else { "ready" };
            Map::from([("state".into(), Value::Text(next_state.into()))])
        }
        ("submit_request", "table") => {
            let summary = if input.trim().is_empty() {
                "Synthetic request approved".to_owned()
            } else {
                input.trim().chars().take(64).collect()
            };
            if let Some(Value::List(mut rows)) = target.get("rows").cloned() {
                rows.push(Value::List(vec![
                    Value::Text(format!("REV-{next_rev}")),
                    Value::Text(summary),
                    Value::Text("Verified".into()),
                ]));
                Map::from([("rows".into(), Value::List(rows))])
            } else if let Some(Value::List(mut items)) = target.get("items").cloned() {
                items.push(Value::Text(summary));
                Map::from([("items".into(), Value::List(items))])
            } else {
                return None;
            }
        }
        _ => return None,
    };
    let frame = Frame {
        view,
        rev: next_rev,
        change: Change::Set(object.to_owned(), props),
    };
    session.apply(frame, false).ok()
}

async fn studio_page() -> Html<&'static str> {
    Html(include_str!("studio.html"))
}

async fn studio_js() -> ([(&'static str, &'static str); 1], &'static str) {
    (
        [("content-type", "text/javascript; charset=utf-8")],
        include_str!("studio.js"),
    )
}

fn check_json_ct(headers: &HeaderMap) -> bool {
    headers.get_all("content-type").iter().count() == 1
        && headers
            .get("content-type")
            .and_then(|v| v.to_str().ok())
            .is_some_and(|v| v.starts_with("application/json"))
}

async fn create_session(
    State(state): State<Arc<Mutex<StudioState>>>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Json<StudioResponse>, StatusCode> {
    if !check_json_ct(&headers) {
        return Err(StatusCode::FORBIDDEN);
    }
    let req: NewSessionReq = serde_json::from_slice(&body).map_err(|_| StatusCode::BAD_REQUEST)?;
    let mut guard = state.lock().map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
    let seq = guard.counter.fetch_add(1, Ordering::Relaxed) + 1;
    let sid = format!("s_{seq}");
    let owner = guard
        .pool
        .open(identity(&sid), now_secs())
        .map_err(|_| StatusCode::TOO_MANY_REQUESTS)?;
    let mut results = Vec::new();
    let mut stream = crate::Stream::default();
    stream.feed(template_frames(&req.template).as_bytes(), |res| {
        let out = match res.and_then(|f| owner.model.apply(f, false)) {
            Ok(rev) => FrameOutcome {
                rev,
                status: "ok".into(),
            },
            Err(code) => FrameOutcome {
                rev: owner.model.rev(),
                status: code.into(),
            },
        };
        results.push(out);
    });
    let _ = stream.finish();
    let snapshot = owner.model.clone();
    record_audit(
        &mut guard,
        "session",
        "ok",
        snapshot.rev(),
        &format!("Opened template '{}'", req.template),
    );
    Ok(Json(build_response(sid, &snapshot, results, &guard.audit)))
}

async fn apply_frames(
    State(state): State<Arc<Mutex<StudioState>>>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Json<StudioResponse>, StatusCode> {
    if !check_json_ct(&headers) {
        return Err(StatusCode::FORBIDDEN);
    }
    let req: FrameReq = serde_json::from_slice(&body).map_err(|_| StatusCode::BAD_REQUEST)?;
    if req.sid.is_empty() || req.sid.len() > 64 || req.ndjson.len() > 131_072 {
        return Err(StatusCode::BAD_REQUEST);
    }
    let mut guard = state.lock().map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
    let key = identity(&req.sid);
    let owner = guard
        .pool
        .resume(&key, now_secs())
        .map_err(|_| StatusCode::FORBIDDEN)?;
    let mut stream = crate::Stream::default();
    let mut results = Vec::new();
    let mut raw_frames = Vec::new();
    let mut input = req.ndjson;
    if !input.ends_with('\n') {
        input.push('\n');
    }
    stream.feed(input.as_bytes(), |res| raw_frames.push(res));
    let finish_err = stream.finish().err();
    if let Some(code) = finish_err {
        results.push(FrameOutcome {
            rev: owner.model.rev(),
            status: code.into(),
        });
    } else if req.atomic {
        match raw_frames
            .into_iter()
            .collect::<noka_core::Result<Vec<_>>>()
            .and_then(|frames| owner.model.compose(frames))
        {
            Ok(rev) => results.push(FrameOutcome {
                rev,
                status: "ok".into(),
            }),
            Err(code) => results.push(FrameOutcome {
                rev: owner.model.rev(),
                status: code.into(),
            }),
        }
    } else {
        for item in raw_frames {
            let before = owner.model.rev();
            match item.and_then(|f| owner.model.apply(f, req.recovery)) {
                Ok(rev) => results.push(FrameOutcome {
                    rev,
                    status: if rev == before { "retry" } else { "ok" }.into(),
                }),
                Err(code) => results.push(FrameOutcome {
                    rev: before,
                    status: code.into(),
                }),
            }
        }
    }
    let last_code = results
        .last()
        .map_or("E_FRAME".to_owned(), |r| r.status.clone());
    let snapshot = owner.model.clone();
    record_audit(
        &mut guard,
        "frame",
        &last_code,
        snapshot.rev(),
        &format!(
            "Processed {} frame(s){}",
            results.len(),
            if req.recovery { " [recovery]" } else { "" }
        ),
    );
    Ok(Json(build_response(
        req.sid,
        &snapshot,
        results,
        &guard.audit,
    )))
}

async fn dispatch_event(
    State(state): State<Arc<Mutex<StudioState>>>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Json<StudioResponse>, StatusCode> {
    if !check_json_ct(&headers) {
        return Err(StatusCode::FORBIDDEN);
    }
    let req: EventReq = serde_json::from_slice(&body).map_err(|_| StatusCode::BAD_REQUEST)?;
    let mut guard = state.lock().map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
    let key = identity(&req.sid);
    let owner = guard
        .pool
        .resume(&key, now_secs())
        .map_err(|_| StatusCode::FORBIDDEN)?;

    let grant = STUDIO_ACTIONS
        .iter()
        .find(|(name, _)| *name == req.action)
        .map(|(name, sensitive)| Grant {
            scope: Scope {
                principal: key.principal.clone(),
                tenant: key.tenant.clone(),
                session: key.session.clone(),
                view: key.view.clone(),
                object: req.object.clone(),
                permission: "studio_synthetic".into(),
                action: (*name).into(),
            },
            sensitive: *sensitive,
            validate: |s| s.len() <= 256,
        });

    let event = Event {
        scope: Scope {
            principal: key.principal.clone(),
            tenant: key.tenant.clone(),
            session: key.session.clone(),
            view: key.view.clone(),
            object: req.object.clone(),
            permission: "studio_synthetic".into(),
            action: req.action.clone(),
        },
        id: req.id.clone(),
        revision: req.rev,
        input: req.input.clone(),
    };

    let current = owner.model.rev();
    let outcome = owner
        .events
        .consume(grant.as_ref(), event, current, req.confirmed);

    let (status, detail) = match outcome {
        Ok(true) => {
            let mutated =
                apply_action_mutation(&mut owner.model, &req.action, &req.object, &req.input);
            (
                "dispatch".to_owned(),
                format!(
                    "action={} object={} rev={}",
                    req.action,
                    req.object,
                    mutated.unwrap_or(current)
                ),
            )
        }
        Ok(false) => (
            "retry".to_owned(),
            format!("deduplicated event id={}", req.id),
        ),
        Err(code) => (
            code.to_owned(),
            format!("rejected action={} confirmed={}", req.action, req.confirmed),
        ),
    };
    let rev = owner.model.rev();
    let snapshot = owner.model.clone();
    record_audit(&mut guard, "event", &status, rev, &detail);
    let results = vec![FrameOutcome { rev, status }];
    Ok(Json(build_response(
        req.sid,
        &snapshot,
        results,
        &guard.audit,
    )))
}

/// Mount the native Rust interactive Noka Studio routes (`/studio`, `/studio/*`).
pub fn router() -> Router {
    let state = Arc::new(Mutex::new(StudioState {
        pool: Pool::new(64, 1800),
        counter: AtomicU64::new(0),
        audit: Vec::new(),
    }));
    Router::new()
        .route("/studio", get(studio_page))
        .route("/studio.js", get(studio_js))
        .route("/studio/session", post(create_session))
        .route("/studio/frame", post(apply_frames))
        .route("/studio/event", post(dispatch_event))
        .layer(DefaultBodyLimit::max(196_608))
        .with_state(state)
}
