#![forbid(unsafe_code)]
use std::collections::{BTreeMap, BTreeSet};

pub type Map = BTreeMap<String, Value>;
pub type Result<T> = std::result::Result<T, &'static str>;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Value {
    Text(String),
    Number(i64),
    Flag(bool),
    List(Vec<Self>),
    Object(Map),
}

const BAD: &str = "E_SCHEMA";
const LIMIT: &str = "E_LIMIT";
const ID: &str = "E_ID";
pub const MAX: i64 = 9_007_199_254_740_991;

/// Validate a protocol v1 identifier (`^[a-z][a-z0-9_]{0,63}$`).
#[must_use]
pub fn is_valid_id(s: &str) -> bool {
    valid(s)
}

fn valid(s: &str) -> bool {
    s.len() <= 64
        && s.as_bytes().first().is_some_and(u8::is_ascii_lowercase)
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

fn string(v: Option<&Value>) -> Result<&str> {
    if let Some(Value::Text(s)) = v {
        Ok(s)
    } else {
        Err(BAD)
    }
}

fn identifier(v: Option<&Value>) -> Result<&str> {
    let s = string(v)?;
    if valid(s) { Ok(s) } else { Err(ID) }
}

fn opt_string(n: &Map, key: &str, expected: &mut usize) -> Result<bool> {
    if let Some(v) = n.get(key) {
        string(Some(v))?;
        *expected += 1;
        Ok(true)
    } else {
        Ok(false)
    }
}

fn opt_id(n: &Map, key: &str, expected: &mut usize) -> Result<bool> {
    if let Some(v) = n.get(key) {
        identifier(Some(v))?;
        *expected += 1;
        Ok(true)
    } else {
        Ok(false)
    }
}

fn object(v: &Value) -> Result<&Map> {
    if let Value::Object(m) = v {
        Ok(m)
    } else {
        Err(BAD)
    }
}

fn string_list(v: Option<&Value>) -> Result<&[Value]> {
    if let Some(Value::List(xs)) = v
        && xs.iter().all(|x| matches!(x, Value::Text(_)))
    {
        Ok(xs)
    } else {
        Err(BAD)
    }
}

fn safe_int(v: &Value) -> bool {
    matches!(v, Value::Number(i) if (-MAX..=MAX).contains(i))
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Frame {
    pub view: String,
    pub rev: i64,
    pub change: Change,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Change {
    Init(Map),
    Append(String, Map),
    Set(String, Map),
    Remove(String),
    Snapshot(Map, Vec<String>),
}

/// Parse a decoded message into a typed protocol frame.
/// # Errors
/// Returns a protocol error for malformed fields.
pub fn parse(m: &Map) -> Result<Frame> {
    if m.get("v") != Some(&Value::Number(1)) {
        return Err("E_VERSION");
    }
    let view = identifier(m.get("view"))?.to_owned();
    let Some(Value::Number(rev)) = m.get("rev") else {
        return Err(BAD);
    };
    let get = |key: &str| m.get(key).ok_or(BAD);
    let node = |key: &str| object(get(key)?).cloned();
    let name = |key: &str| identifier(m.get(key)).map(str::to_owned);
    let change = match (string(m.get("op"))?, m.len()) {
        ("init", 5) => Change::Init(node("root")?),
        ("append", 6) => Change::Append(name("parent")?, node("node")?),
        ("set", 6) => Change::Set(name("id")?, node("props")?),
        ("remove", 5) => Change::Remove(name("id")?),
        ("snapshot", 6) => {
            let Value::List(ids) = get("retired")? else {
                return Err(BAD);
            };
            let mut retired = Vec::new();
            let mut seen = BTreeSet::new();
            for id in ids {
                let key = identifier(Some(id))?;
                if !seen.insert(key) {
                    return Err(ID);
                }
                retired.push(key.to_owned());
            }
            Change::Snapshot(node("root")?, retired)
        }
        _ => return Err(BAD),
    };
    Ok(Frame {
        view,
        rev: *rev,
        change,
    })
}

fn schema_table(n: &Map, expected: &mut usize) -> Result<()> {
    if n.contains_key("items") {
        string_list(n.get("items"))?;
        *expected += 1;
        return Ok(());
    }
    let cols = string_list(n.get("columns"))?;
    if cols.is_empty() {
        return Err(BAD);
    }
    let Some(Value::List(rows)) = n.get("rows") else {
        return Err(BAD);
    };
    for row in rows {
        let cells = string_list(Some(row))?;
        if cells.len() != cols.len() {
            return Err(BAD);
        }
    }
    *expected += 2;
    Ok(())
}

fn schema_chart(n: &Map, expected: &mut usize) -> Result<()> {
    let Some(Value::List(xs)) = n.get("items") else {
        return Err(BAD);
    };
    if !xs.iter().all(safe_int) {
        return Err(BAD);
    }
    *expected += 1;
    if let Some(labels) = n.get("labels") {
        let ls = string_list(Some(labels))?;
        if ls.len() != xs.len() {
            return Err(BAD);
        }
        *expected += 1;
    }
    opt_string(n, "unit", expected)?;
    Ok(())
}

fn schema(n: &Map) -> Result<()> {
    let kind = string(n.get("type"))?;
    let mut expected = 2usize;
    if let Some(st) = n.get("state") {
        if !matches!(string(Some(st))?, "ready" | "loading" | "empty" | "error") {
            return Err(BAD);
        }
        expected += 1;
    }
    match kind {
        "stack" | "grid" | "tabs" => {
            if !matches!(n.get("children"), Some(Value::List(_))) {
                return Err(BAD);
            }
            expected += 1;
            opt_string(n, "label", &mut expected)?;
            return if n.len() == expected {
                Ok(())
            } else {
                Err(BAD)
            };
        }
        _ => {
            string(n.get("label"))?;
            expected += 1;
        }
    }
    match kind {
        "heading" | "text" => {}
        "button" => {
            let has_action = opt_id(n, "action", &mut expected)?;
            let has_object = opt_id(n, "object", &mut expected)?;
            if has_object && !has_action {
                return Err(BAD);
            }
        }
        "metric" => {
            if !n.get("value").is_some_and(safe_int) {
                return Err(BAD);
            }
            expected += 1;
            opt_string(n, "unit", &mut expected)?;
        }
        "checkbox" => {
            if !matches!(n.get("value"), Some(Value::Flag(_))) {
                return Err(BAD);
            }
            expected += 1;
        }
        "input" => {
            string(n.get("value"))?;
            expected += 1;
            opt_string(n, "placeholder", &mut expected)?;
            opt_id(n, "filter_target", &mut expected)?;
        }
        "select" => {
            let xs = string_list(n.get("items"))?;
            let val = n.get("value").ok_or(BAD)?;
            if !matches!(val, Value::Text(_)) || !xs.contains(val) {
                return Err(BAD);
            }
            expected += 2;
            opt_id(n, "filter_target", &mut expected)?;
        }
        "table" => schema_table(n, &mut expected)?,
        "line" | "bar" => schema_chart(n, &mut expected)?,
        "diff" | "evidence" => {
            string_list(n.get("items"))?;
            expected += 1;
        }
        _ => return Err(BAD),
    }
    if n.len() == expected {
        Ok(())
    } else {
        Err(BAD)
    }
}

fn scan(
    n: &Map,
    depth: usize,
    parent: &str,
    ids: &mut BTreeMap<String, (String, String)>,
    bytes: &mut usize,
) -> Result<()> {
    if depth > 32 || ids.len() >= 2048 {
        return Err(LIMIT);
    }
    let id = identifier(n.get("id"))?;
    schema(n)?;
    if ids
        .insert(id.into(), (string(n.get("type"))?.into(), parent.into()))
        .is_some()
    {
        return Err(ID);
    }
    *bytes += 2;
    for (key, v) in n {
        *bytes += key.len() + 4;
        if key == "children" {
            *bytes += 2;
            if let Value::List(xs) = v {
                for x in xs {
                    scan(object(x)?, depth + 1, id, ids, bytes)?;
                }
            }
        } else {
            *bytes += size(v);
        }
    }
    if *bytes > 4_194_304 {
        return Err(LIMIT);
    }
    Ok(())
}

fn size(v: &Value) -> usize {
    match v {
        Value::Text(s) => s.len() + 3,
        Value::List(xs) => xs.iter().map(size).sum::<usize>() + 2,
        Value::Object(m) => 2 + m.iter().map(|(k, x)| k.len() + 4 + size(x)).sum::<usize>(),
        Value::Number(_) | Value::Flag(_) => 18,
    }
}

fn edit(n: &mut Map, id: &str, op: &Change) -> Result<bool> {
    if string(n.get("id"))? == id {
        match op {
            Change::Append(_, child) => {
                let Some(Value::List(xs)) = n.get_mut("children") else {
                    return Err("E_PARENT");
                };
                xs.push(Value::Object(child.clone()));
            }
            Change::Set(_, props) => {
                if props.is_empty()
                    || props
                        .keys()
                        .any(|k| matches!(k.as_str(), "id" | "type" | "children"))
                {
                    return Err(BAD);
                }
                n.extend(props.clone());
            }
            _ => return Err("E_PARENT"),
        }
        return Ok(true);
    }
    if let Some(Value::List(xs)) = n.get_mut("children") {
        for i in 0..xs.len() {
            let Value::Object(child) = &mut xs[i] else {
                return Err(BAD);
            };
            if matches!(op, Change::Remove(_)) && string(child.get("id"))? == id {
                xs.remove(i);
                return Ok(true);
            }
            if edit(child, id, op)? {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

#[derive(Clone, Default, Debug, Eq, PartialEq)]
pub struct Local {
    pub focus: bool,
    pub selection: (usize, usize),
    pub dirty: Option<String>,
    pub expanded: BTreeSet<String>,
    pub filter: String,
    pub pending: Option<String>,
}

impl Local {
    pub fn reset(&mut self) {
        self.dirty = None;
        self.pending = None;
    }

    pub fn acknowledge(&mut self, event: &str) {
        if self.pending.as_deref() == Some(event) {
            self.reset();
        }
    }
}

#[derive(Clone, Default, Debug, Eq, PartialEq)]
pub struct Session {
    root: Map,
    last: Option<Frame>,
    live: BTreeMap<String, (String, String)>,
    retired: BTreeSet<String>,
    local: BTreeMap<String, Local>,
}

impl Session {
    /// Commit a bounded group of ordinary UI edits together. Snapshots require
    /// the separate authenticated recovery path.
    /// # Errors
    /// Returns the first protocol error without changing the session.
    pub fn compose(&mut self, frames: Vec<Frame>) -> Result<i64> {
        if frames.is_empty() || frames.len() > 128 {
            return Err(LIMIT);
        }
        let mut candidate = self.clone();
        for frame in frames {
            candidate.apply(frame, false)?;
        }
        *self = candidate;
        Ok(self.rev())
    }

    #[must_use]
    pub fn root(&self) -> &Map {
        &self.root
    }

    #[must_use]
    pub fn rev(&self) -> i64 {
        self.last.as_ref().map_or(0, |f| f.rev)
    }

    #[must_use]
    pub fn view(&self) -> Option<&str> {
        self.last.as_ref().map(|f| f.view.as_str())
    }

    pub fn local(&mut self, id: &str) -> Option<&mut Local> {
        self.live
            .contains_key(id)
            .then(|| self.local.entry(id.into()).or_default())
    }

    pub fn live_ids(&self) -> impl Iterator<Item = &str> {
        self.live.keys().map(String::as_str)
    }

    pub fn retired_ids(&self) -> impl Iterator<Item = &str> {
        self.retired.iter().map(String::as_str)
    }

    #[must_use]
    pub fn node_kind(&self, id: &str) -> Option<&str> {
        self.live.get(id).map(|(kind, _)| kind.as_str())
    }

    #[must_use]
    pub fn state(&self, id: &str) -> Option<&Local> {
        self.local.get(id)
    }

    /// Apply one frame. Only the authenticated host may allow recovery.
    /// # Errors
    /// Invalid or out of sequence changes leave the session intact.
    pub fn apply(&mut self, f: Frame, recovery: bool) -> Result<i64> {
        let snapshot = matches!(f.change, Change::Snapshot(..));
        if (snapshot && !recovery) || self.last.as_ref().is_some_and(|x| x.view != f.view) {
            return Err("E_DENIED");
        }
        if self.last.as_ref() == Some(&f) {
            return Ok(f.rev);
        }
        if !valid(&f.view) {
            return Err(ID);
        }
        if f.rev <= self.rev() || f.rev > MAX || (!snapshot && f.rev != self.rev() + 1) {
            return Err("E_REV");
        }
        let mut retired = self.retired.clone();
        let root = match &f.change {
            Change::Init(root) if self.last.is_none() => root.clone(),
            Change::Snapshot(root, old) => {
                let ids: BTreeSet<_> = old.iter().cloned().collect();
                if ids.len() != old.len()
                    || !ids.is_superset(&retired)
                    || old.iter().any(|s| !valid(s))
                {
                    return Err(ID);
                }
                retired = ids;
                root.clone()
            }
            Change::Append(id, _) | Change::Remove(id) | Change::Set(id, _)
                if self.last.is_some() =>
            {
                if !valid(id) {
                    return Err(ID);
                }
                let mut root = self.root.clone();
                if !edit(&mut root, id, &f.change)? {
                    return Err("E_PARENT");
                }
                root
            }
            _ => return Err("E_REV"),
        };
        let mut live = BTreeMap::new();
        scan(&root, 1, "", &mut live, &mut 0)?;
        for (id, kind) in &self.live {
            match live.get(id) {
                Some(k) if k != kind => return Err(ID),
                None => {
                    if snapshot && !retired.contains(id) {
                        return Err(ID);
                    }
                    retired.insert(id.clone());
                }
                _ => (),
            }
        }
        if live.keys().any(|k| retired.contains(k)) {
            return Err(ID);
        }
        if live.len() + retired.len() > 8192 {
            return Err(LIMIT);
        }
        self.local.retain(|k, _| live.contains_key(k));
        for local in self.local.values_mut() {
            local.expanded.retain(|child| live.contains_key(child));
        }
        self.root = root;
        self.live = live;
        self.retired = retired;
        self.last = Some(f);
        Ok(self.rev())
    }
}

pub mod events;
pub mod pool;
