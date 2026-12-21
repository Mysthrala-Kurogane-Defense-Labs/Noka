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
fn object(v: &Value) -> Result<&Map> {
    if let Value::Object(m) = v {
        Ok(m)
    } else {
        Err(BAD)
    }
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
/// Parse a decoded message.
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
fn schema(n: &Map) -> Result<()> {
    use Value::{Flag, List, Number, Text};
    let kind = string(n.get("type"))?;
    if n.get("state").is_some()
        && !matches!(
            string(n.get("state"))?,
            "ready" | "loading" | "empty" | "error"
        )
    {
        return Err(BAD);
    }
    let len = n.len() - usize::from(n.contains_key("state"));
    let v = n.get("value");
    let items = n.get("items");
    let strings = matches!(items,Some(List(xs)) if xs.iter().all(|x|matches!(x,Text(_))));
    let number = |x: &Value| matches!(x,Number(i) if (-MAX..=MAX).contains(i));
    let ok = match kind {
        "stack" | "grid" | "tabs" => {
            return if len == 3 && matches!(n.get("children"), Some(List(_))) {
                Ok(())
            } else {
                Err(BAD)
            };
        }
        "heading" | "text" | "button" => len == 3,
        "metric" => len == 4 && v.is_some_and(number),
        "checkbox" => len == 4 && matches!(v, Some(Flag(_))),
        "input" => len == 4 && matches!(v, Some(Text(_))),
        "select" => {
            len == 5
                && strings
                && matches!(items,Some(List(xs)) if v.is_some_and(|x|xs.contains(x)))
        }
        "table" | "diff" | "evidence" => len == 4 && strings,
        "line" | "bar" => len == 4 && matches!(items,Some(List(xs)) if xs.iter().all(number)),
        _ => false,
    };
    if ok && matches!(n.get("label"), Some(Text(_))) {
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
        _ => 18,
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
    pub fn local(&mut self, id: &str) -> Option<&mut Local> {
        self.live
            .contains_key(id)
            .then(|| self.local.entry(id.into()).or_default())
    }
    pub fn live_ids(&self) -> impl Iterator<Item = &str> {
        self.live.keys().map(String::as_str)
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
pub mod pool;
