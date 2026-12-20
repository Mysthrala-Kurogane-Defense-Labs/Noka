#![forbid(unsafe_code)]
use noka_core::{Map, Session, Value};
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
fn table(label: &str, xs: &[Value]) -> String {
    let rows = xs
        .iter()
        .map(|x| format!("<tr><td>{}</td></tr>", text(x)))
        .collect::<Vec<_>>()
        .concat();
    format!("<table><caption>{label}</caption><tbody>{rows}</tbody></table>")
}
fn chart(kind: &str, label: &str, xs: &[Value]) -> String {
    let ys = xs
        .iter()
        .filter_map(|x| {
            if let Value::Number(n) = x {
                Some(i128::from(*n))
            } else {
                None
            }
        })
        .collect::<Vec<_>>();
    let max = ys.iter().map(|value| value.abs()).max().unwrap_or(1).max(1);
    let mut coords = Vec::new();
    for (i, y) in ys.iter().enumerate() {
        let x = 10 + i * 480 / ys.len();
        let h = y * 90 / max;
        let top = 100 - h;
        coords.push(if kind == "line" {
            format!("{x},{top}")
        } else {
            format!(
                "<rect x='{x}' y='{}' width='{}' height='{}'/>",
                top.min(100),
                (360 / ys.len()).max(1),
                h.abs()
            )
        });
    }
    let points = coords.join(" ");
    let marks = if kind == "line" {
        format!("<polyline fill='none' stroke='currentColor' stroke-width='3' points='{points}'/>")
    } else {
        points
    };
    format!(
        "<figure><svg aria-hidden='true' viewBox='0 0 500 200' fill='currentColor'>{marks}</svg>{}</figure>",
        table(label, xs)
    )
}
fn node(n: &Map, s: &Session, query: &str) -> String {
    let (Value::Text(id), Value::Text(kind)) = (&n["id"], &n["type"]) else {
        return String::new();
    };
    let get = |key: &str| n.get(key).map_or_default(text);
    let label = get("label");
    let state = get("state");
    let value = s
        .state(id)
        .and_then(|l| l.dirty.as_deref())
        .map_or_else(|| get("value"), esc);
    let xs = match n.get("items") {
        Some(Value::List(xs)) => xs.as_slice(),
        _ => &[],
    };
    let body = if !state.is_empty() && state != "ready" {
        format!("<p role='status'>{state}</p>")
    } else {
        match kind.as_str() {
            "stack" | "grid" | "tabs" => {
                let Some(Value::List(children)) = n.get("children") else {
                    return String::new();
                };
                children
                    .iter()
                    .filter_map(|c| {
                        if let Value::Object(child) = c {
                            let inner = node(child, s, query);
                            Some(if kind == "tabs" {
                                let key = text(&child["id"]);
                                let open = if s.state(id).is_some_and(|l| l.expanded.contains(&key)) { " open" } else { "" };
                                format!("<details id='tab-{key}'{open}><summary>{key}</summary>{inner}</details>")
                            } else {
                                inner
                            })
                        } else {
                            None
                        }
                    })
                    .collect()
            }
            "heading" => format!("<h2>{label}</h2>"),
            "text" => format!("<p>{label}</p>"),
            "metric" => {
                format!("<strong>{label}</strong> <output aria-live='polite'>{value}</output>")
            }
            "input" => {
                let value = if id == "filter" && !query.is_empty() {
                    esc(query)
                } else {
                    value
                };
                format!("<label>{label} <input name='{id}' value='{value}'></label>")
            }
            "checkbox" => format!(
                "<label><input name='{id}' type='checkbox' {}>{label}</label>",
                if value == "true" { "checked" } else { "" }
            ),
            "button" => format!("<button disabled>{label}</button>"),
            "select" => {
                let extra = if xs.iter().any(|x| text(x) == value) {
                    String::new()
                } else {
                    format!("<option selected>{value}</option>")
                };
                let options = xs
                    .iter()
                    .map(|x| {
                        let a = text(x);
                        format!(
                            "<option {}>{a}</option>",
                            if a == value { "selected" } else { "" }
                        )
                    })
                    .collect::<Vec<_>>()
                    .concat();
                format!("<label>{label}<select name='{id}'>{extra}{options}</select></label>")
            }
            "table" => table(&label, xs),
            "line" | "bar" => chart(kind, &label, xs),
            "diff" => format!(
                "<h3>{label}</h3><pre>{}</pre>",
                xs.iter().map(text).collect::<Vec<_>>().join("\n")
            ),
            "evidence" => {
                let needle = query.to_lowercase();
                let rows = xs.iter().map(|x| {
                    let hidden = if matches!(x,Value::Text(a) if a.to_lowercase().contains(&needle)) { "" } else { " hidden" };
                    format!("<li{hidden}>{}</li>",text(x))
                }).collect::<Vec<_>>().concat();
                format!("<h3>{label}</h3><ul>{rows}</ul>")
            }
            _ => String::new(),
        }
    };
    format!("<section id='n-{id}' class='{kind}'>{body}</section>")
}
#[must_use]
pub fn render(s: &Session, query: &str) -> String {
    if s.rev() == 0 {
        return String::new();
    }
    let query = s
        .state("filter")
        .and_then(|l| l.dirty.as_deref())
        .unwrap_or(query);
    let body = node(s.root(), s, query);
    let live = s.live_ids().collect::<Vec<_>>().join(" ");
    format!(
        "<form method='get' data-live='{live}'>{body}<button>Apply</button> <a href='/'>Reset</a></form>"
    )
}
