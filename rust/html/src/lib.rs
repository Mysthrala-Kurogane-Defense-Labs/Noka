#![forbid(unsafe_code)]
use noka_core::{Map, Session, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

/// Host rendering options. By default, no actions are allowed (deny by default).
#[derive(Clone, Debug, Default)]
pub struct Options<'a> {
    pub query: &'a str,
    pub allowed_actions: BTreeSet<String>,
    pub wrap_form: bool,
    pub reset_href: &'a str,
}

impl<'a> Options<'a> {
    #[must_use]
    pub fn fragment(query: &'a str) -> Self {
        Self {
            query,
            allowed_actions: BTreeSet::new(),
            wrap_form: false,
            reset_href: "/",
        }
    }

    #[must_use]
    pub fn form(query: &'a str) -> Self {
        Self {
            query,
            allowed_actions: BTreeSet::new(),
            wrap_form: true,
            reset_href: "/",
        }
    }

    #[must_use]
    pub fn is_allowed(&self, action: &str, object: &str) -> bool {
        self.allowed_actions.contains(action)
            || self.allowed_actions.contains(&format!("{action}:{object}"))
    }
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn text(x: &Value) -> String {
    match x {
        Value::Text(s) => esc(s),
        Value::Number(n) => n.to_string(),
        Value::Flag(b) => b.to_string(),
        _ => String::new(),
    }
}

fn raw_text(x: &Value) -> &str {
    if let Value::Text(s) = x { s } else { "" }
}

fn collect_filters(n: &Map, s: &Session, fallback: &str, out: &mut BTreeMap<String, String>) {
    if let (Some(Value::Text(id)), Some(Value::Text(kind))) = (n.get("id"), n.get("type")) {
        if matches!(kind.as_str(), "input" | "select") {
            let val = s.state(id).and_then(|l| l.dirty.as_deref()).map_or_else(
                || {
                    if id == "filter" && !fallback.is_empty() {
                        fallback.to_owned()
                    } else {
                        n.get("value").map_or_default(|v| raw_text(v).to_owned())
                    }
                },
                ToOwned::to_owned,
            );
            if !val.is_empty() {
                if let Some(Value::Text(target)) = n.get("filter_target") {
                    out.insert(target.clone(), val.to_lowercase());
                } else if id == "filter" {
                    out.insert("*".into(), val.to_lowercase());
                }
            }
        }
        if let Some(Value::List(children)) = n.get("children") {
            for child in children {
                if let Value::Object(m) = child {
                    collect_filters(m, s, fallback, out);
                }
            }
        }
    }
}

fn active_needle<'a>(
    id: &str,
    filters: &'a BTreeMap<String, String>,
    fallback: &'a str,
) -> &'a str {
    filters
        .get(id)
        .or_else(|| filters.get("*"))
        .map_or(fallback, String::as_str)
}

fn simple_table(label: &str, xs: &[Value], needle: &str) -> String {
    let mut rows = String::new();
    for x in xs {
        let plain = raw_text(x);
        let hidden = if needle.is_empty() || plain.to_lowercase().contains(needle) {
            ""
        } else {
            " hidden"
        };
        let _ = write!(rows, "<tr{hidden}><td>{}</td></tr>", text(x));
    }
    format!("<table><caption>{label}</caption><tbody>{rows}</tbody></table>")
}

fn structured_table(label: &str, cols: &[Value], rows: &[Value], needle: &str) -> String {
    let mut head = String::new();
    for col in cols {
        let _ = write!(head, "<th scope='col'>{}</th>", text(col));
    }
    let mut body = String::new();
    for row in rows {
        if let Value::List(cells) = row {
            let matches = needle.is_empty()
                || cells
                    .iter()
                    .any(|c| raw_text(c).to_lowercase().contains(needle));
            let hidden = if matches { "" } else { " hidden" };
            body.push_str("<tr");
            body.push_str(hidden);
            body.push('>');
            for cell in cells {
                let _ = write!(body, "<td>{}</td>", text(cell));
            }
            body.push_str("</tr>");
        }
    }
    format!(
        "<div class='table-scroll'><table><caption>{label}</caption><thead><tr>{head}</tr></thead><tbody>{body}</tbody></table></div>"
    )
}

fn chart_table(label: &str, unit: &str, labels: Option<&[Value]>, xs: &[Value]) -> String {
    let caption = if unit.is_empty() {
        label.to_owned()
    } else {
        format!("{label} ({unit})")
    };
    if let Some(ls) = labels {
        let mut rows = String::new();
        for (lbl, val) in ls.iter().zip(xs.iter()) {
            let _ = write!(
                rows,
                "<tr><th scope='row'>{}</th><td>{}</td></tr>",
                text(lbl),
                text(val)
            );
        }
        let val_head = if unit.is_empty() {
            "Value".to_owned()
        } else {
            format!("Value ({unit})")
        };
        format!(
            "<table><caption>{caption}</caption><thead><tr><th scope='col'>Point</th><th scope='col'>{val_head}</th></tr></thead><tbody>{rows}</tbody></table>"
        )
    } else {
        simple_table(&caption, xs, "")
    }
}

fn chart(kind: &str, label: &str, unit: &str, labels: Option<&[Value]>, xs: &[Value]) -> String {
    let ys: Vec<i128> = xs
        .iter()
        .filter_map(|x| {
            if let Value::Number(n) = x {
                Some(i128::from(*n))
            } else {
                None
            }
        })
        .collect();
    let lo = ys.iter().copied().min().unwrap_or(0).min(0);
    let hi = ys.iter().copied().max().unwrap_or(0).max(0);
    let scale = |v: i128| 185 - (v - lo) * 170 / (hi - lo).max(1);
    let baseline = scale(0);
    let mut points = Vec::new();
    let mut marks = String::new();
    let width = (360 / ys.len().max(1)).max(1);
    let unit_suffix = if unit.is_empty() {
        String::new()
    } else {
        format!(" {unit}")
    };
    for (i, y) in ys.iter().enumerate() {
        let top = scale(*y);
        let tip = labels.and_then(|ls| ls.get(i)).map_or_else(
            || format!("{y}{unit_suffix}"),
            |l| format!("{}: {y}{unit_suffix}", text(l)),
        );
        if kind == "line" {
            let x = if ys.len() == 1 {
                250
            } else {
                10 + i * 480 / (ys.len() - 1)
            };
            points.push(format!("{x},{top}"));
            let _ = write!(
                marks,
                "<circle cx='{x}' cy='{top}' r='4'><title>{tip}</title></circle>"
            );
        } else {
            let x = 10 + i * 480 / ys.len() + 60 / ys.len();
            let start = top.min(baseline);
            let height = top.abs_diff(baseline);
            let _ = write!(
                marks,
                "<rect x='{x}' y='{start}' width='{width}' height='{height}' rx='3'><title>{tip}</title></rect>"
            );
        }
    }
    let curve = if kind == "line" && !points.is_empty() {
        let pts = points.join(" ");
        format!(
            "<polyline fill='none' stroke='currentColor' stroke-width='3' stroke-linejoin='round' points='{pts}'/>"
        )
    } else {
        String::new()
    };
    let axis = labels
        .filter(|ls| !ls.is_empty())
        .map_or_else(String::new, |ls| {
            let spans = ls
                .iter()
                .map(|l| format!("<span>{}</span>", text(l)))
                .collect::<Vec<_>>()
                .concat();
            format!("<div class='chart-axis' aria-hidden='true'>{spans}</div>")
        });
    format!(
        "<figure><svg aria-hidden='true' viewBox='0 0 500 200' fill='currentColor'><path d='M5 {baseline}H495' stroke='currentColor' opacity='.35'/>{curve}{marks}</svg>{axis}{}</figure>",
        chart_table(label, unit, labels, xs)
    )
}

struct Ctx<'a> {
    session: &'a Session,
    options: &'a Options<'a>,
    filters: BTreeMap<String, String>,
    fallback: String,
}

fn render_leaf(id: &str, kind: &str, label: &str, value: &str, n: &Map, ctx: &Ctx<'_>) -> String {
    let get = |key: &str| n.get(key).map_or_default(text);
    let xs = match n.get("items") {
        Some(Value::List(xs)) => xs.as_slice(),
        _ => &[],
    };
    match kind {
        "heading" => format!("<h2>{label}</h2>"),
        "text" => format!("<p>{label}</p>"),
        "metric" => {
            let unit = get("unit");
            let unit_html = if unit.is_empty() {
                String::new()
            } else {
                format!(" <span class='metric-unit'>{unit}</span>")
            };
            format!(
                "<strong>{label}</strong> <div class='metric-value'><output aria-live='polite'>{value}</output>{unit_html}</div>"
            )
        }
        "input" => {
            let shown = if id == "filter"
                && !ctx.options.query.is_empty()
                && ctx
                    .session
                    .state(id)
                    .and_then(|l| l.dirty.as_ref())
                    .is_none()
            {
                esc(ctx.options.query)
            } else {
                value.to_owned()
            };
            let ph = get("placeholder");
            let ph_attr = if ph.is_empty() {
                String::new()
            } else {
                format!(" placeholder='{ph}'")
            };
            let target_attr = filter_attr(id, n);
            format!(
                "<label>{label} <input id='field-{id}' name='{id}' value='{shown}'{ph_attr}{target_attr}></label>"
            )
        }
        "checkbox" => format!(
            "<label><input id='field-{id}' name='{id}' type='checkbox'{}>{label}</label>",
            if value == "true" { " checked" } else { "" }
        ),
        "button" => render_button(id, label, n, ctx.options),
        "select" => render_select(id, label, value, n, xs),
        "table" => {
            let needle = active_needle(id, &ctx.filters, &ctx.fallback);
            if let (Some(Value::List(cols)), Some(Value::List(rows))) =
                (n.get("columns"), n.get("rows"))
            {
                structured_table(label, cols, rows, needle)
            } else {
                simple_table(label, xs, needle)
            }
        }
        "line" | "bar" => {
            let unit = get("unit");
            let labels = match n.get("labels") {
                Some(Value::List(ls)) => Some(ls.as_slice()),
                _ => None,
            };
            chart(kind, label, &unit, labels, xs)
        }
        "diff" => format!(
            "<h3>{label}</h3><pre>{}</pre>",
            xs.iter().map(text).collect::<Vec<_>>().join("\n")
        ),
        "evidence" => render_evidence(id, label, xs, &ctx.filters, &ctx.fallback),
        _ => String::new(),
    }
}

fn render_select(id: &str, label: &str, value: &str, n: &Map, xs: &[Value]) -> String {
    let target_attr = filter_attr(id, n);
    let extra = if xs.iter().any(|x| text(x) == value) {
        String::new()
    } else {
        format!("<option selected>{value}</option>")
    };
    let options_html = xs
        .iter()
        .map(|x| {
            let a = text(x);
            format!(
                "<option{}>{a}</option>",
                if a == value { " selected" } else { "" }
            )
        })
        .collect::<Vec<_>>()
        .concat();
    format!(
        "<label>{label}<select id='field-{id}' name='{id}'{target_attr}>{extra}{options_html}</select></label>"
    )
}

fn render_evidence(
    id: &str,
    label: &str,
    xs: &[Value],
    filters: &BTreeMap<String, String>,
    fallback: &str,
) -> String {
    let needle = active_needle(id, filters, fallback);
    let rows = xs
        .iter()
        .map(|x| {
            let hidden = if needle.is_empty() || raw_text(x).to_lowercase().contains(needle) {
                ""
            } else {
                " hidden"
            };
            format!("<li{hidden}>{}</li>", text(x))
        })
        .collect::<Vec<_>>()
        .concat();
    format!("<h3>{label}</h3><ul>{rows}</ul>")
}

fn node(n: &Map, ctx: &Ctx<'_>) -> String {
    let (Some(Value::Text(id)), Some(Value::Text(kind))) = (n.get("id"), n.get("type")) else {
        return String::new();
    };
    let get = |key: &str| n.get(key).map_or_default(text);
    let label = get("label");
    let state = get("state");
    let value = ctx
        .session
        .state(id)
        .and_then(|l| l.dirty.as_deref())
        .map_or_else(|| get("value"), esc);
    let body = if !state.is_empty() && state != "ready" {
        format!("<p role='status'>{state}</p>")
    } else if matches!(kind.as_str(), "stack" | "grid" | "tabs") {
        render_container(id, kind, n, ctx)
    } else {
        render_leaf(id, kind, &label, &value, n, ctx)
    };
    let aria = if matches!(kind.as_str(), "stack" | "grid" | "tabs") && !label.is_empty() {
        format!(" aria-label='{label}'")
    } else {
        String::new()
    };
    format!("<section id='n-{id}' class='{kind}'{aria}>{body}</section>")
}

fn filter_attr(id: &str, n: &Map) -> String {
    if let Some(Value::Text(target)) = n.get("filter_target") {
        format!(" data-filter-target='{target}'")
    } else if id == "filter" {
        " data-filter-target='*'".into()
    } else {
        String::new()
    }
}

fn render_button(id: &str, label: &str, n: &Map, options: &Options<'_>) -> String {
    if let Some(Value::Text(action)) = n.get("action") {
        let object = n
            .get("object")
            .and_then(|v| {
                if let Value::Text(s) = v {
                    Some(s.as_str())
                } else {
                    None
                }
            })
            .unwrap_or(id);
        let disabled = if options.is_allowed(action, object) {
            ""
        } else {
            " disabled"
        };
        format!(
            "<button type='button' data-noka-action='{action}' data-noka-object='{object}' data-noka-node='{id}'{disabled}>{label}</button>"
        )
    } else {
        format!("<button type='button' disabled>{label}</button>")
    }
}

fn render_container(id: &str, kind: &str, n: &Map, ctx: &Ctx<'_>) -> String {
    let Some(Value::List(children)) = n.get("children") else {
        return String::new();
    };
    children
        .iter()
        .filter_map(|c| {
            let Value::Object(child) = c else {
                return None;
            };
            let inner = node(child, ctx);
            Some(if kind == "tabs" {
                let key = child.get("id").map_or_default(text);
                let title = child
                    .get("label")
                    .map(text)
                    .filter(|t| !t.is_empty())
                    .unwrap_or_else(|| key.clone());
                let open = if ctx
                    .session
                    .state(id)
                    .is_some_and(|l| l.expanded.contains(&key))
                {
                    " open"
                } else {
                    ""
                };
                format!("<details id='tab-{key}'{open}><summary>{title}</summary>{inner}</details>")
            } else {
                inner
            })
        })
        .collect()
}

/// Render a validated session using explicit host options.
#[must_use]
pub fn render_with(s: &Session, options: &Options<'_>) -> String {
    if s.rev() == 0 {
        return String::new();
    }
    let fallback = s
        .state("filter")
        .and_then(|l| l.dirty.as_deref())
        .unwrap_or(options.query)
        .to_lowercase();
    let mut filters = BTreeMap::new();
    collect_filters(s.root(), s, options.query, &mut filters);
    let ctx = Ctx {
        session: s,
        options,
        filters,
        fallback,
    };
    let body = node(s.root(), &ctx);
    let live = s.live_ids().collect::<Vec<_>>().join(" ");
    if options.wrap_form {
        let reset = esc(options.reset_href);
        format!(
            "<form method='get' data-live='{live}'>{body}<div class='noka-form-actions'><button type='submit'>Apply</button> <a href='{reset}'>Reset</a></div></form>"
        )
    } else {
        format!(
            "<div class='noka-view' data-rev='{}' data-live='{live}'>{body}</div>",
            s.rev()
        )
    }
}

/// Render an embeddable HTML fragment without a host form wrapper.
#[must_use]
pub fn render_fragment(s: &Session, options: &Options<'_>) -> String {
    let mut opts = options.clone();
    opts.wrap_form = false;
    render_with(s, &opts)
}

/// Render a GET-form-wrapped fragment suitable for no-JS fallback.
#[must_use]
pub fn render(s: &Session, query: &str) -> String {
    render_with(s, &Options::form(query))
}
