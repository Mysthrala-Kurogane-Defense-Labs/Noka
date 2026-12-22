#![forbid(unsafe_code)]
use noka_core::{Frame, MAX, Map, Result, Value, parse};
use serde::de::{self, Deserialize, Deserializer, MapAccess, SeqAccess, Visitor};
use std::fmt;

pub use noka_html as html;

struct Wire(Value);
struct Read;

impl<'a> Deserialize<'a> for Wire {
    fn deserialize<D: Deserializer<'a>>(d: D) -> std::result::Result<Self, D::Error> {
        d.deserialize_any(Read)
    }
}

impl<'a> Visitor<'a> for Read {
    type Value = Wire;

    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("protocol value")
    }

    fn visit_str<E: de::Error>(self, s: &str) -> std::result::Result<Wire, E> {
        Ok(Wire(Value::Text(s.into())))
    }

    fn visit_bool<E: de::Error>(self, b: bool) -> std::result::Result<Wire, E> {
        Ok(Wire(Value::Flag(b)))
    }

    fn visit_u64<E: de::Error>(self, i: u64) -> std::result::Result<Wire, E> {
        self.visit_i64(i.try_into().map_err(E::custom)?)
    }

    fn visit_i64<E: de::Error>(self, i: i64) -> std::result::Result<Wire, E> {
        if (-MAX..=MAX).contains(&i) {
            Ok(Wire(Value::Number(i)))
        } else {
            Err(E::custom("range"))
        }
    }

    fn visit_seq<A: SeqAccess<'a>>(self, mut a: A) -> std::result::Result<Wire, A::Error> {
        let mut xs = vec![];
        while let Some(Wire(x)) = a.next_element()? {
            xs.push(x);
        }
        Ok(Wire(Value::List(xs)))
    }

    fn visit_map<A: MapAccess<'a>>(self, mut a: A) -> std::result::Result<Wire, A::Error> {
        let mut m = Map::new();
        while let Some((k, Wire(v))) = a.next_entry()? {
            if m.insert(k, v).is_some() {
                return Err(de::Error::custom("duplicate"));
            }
        }
        Ok(Wire(Value::Object(m)))
    }
}

/// Decode one complete record without its LF.
/// # Errors
/// Returns a stable framing or schema error.
pub fn decode(bytes: &[u8]) -> Result<Frame> {
    let bytes = bytes.strip_suffix(b"\r").unwrap_or(bytes);
    if bytes.len() > 65536 {
        return Err("E_LIMIT");
    }
    let (mut depth, mut quoted, mut escape) = (0u32, false, false);
    let mut record = std::borrow::Cow::Borrowed(bytes);
    for (i, b) in bytes.iter().enumerate() {
        match b {
            _ if escape => escape = false,
            b'\\' if quoted => escape = true,
            b'"' => quoted = !quoted,
            b'[' | b'{' if !quoted => {
                depth += 1;
                if depth > 32 {
                    return Err("E_LIMIT");
                }
            }
            b']' | b'}' if !quoted => depth = depth.saturating_sub(1),
            // serde_json otherwise classifies the integer -0 as a float.
            b'-' if !quoted
                && bytes.get(i + 1) == Some(&b'0')
                && matches!(
                    bytes.get(i + 2),
                    None | Some(b',' | b'}' | b']' | b' ' | b'\r' | b'\t' | b'\n')
                )
                && (i == 0
                    || matches!(
                        bytes[i - 1],
                        b':' | b',' | b'[' | b' ' | b'\r' | b'\t' | b'\n'
                    )) =>
            {
                record.to_mut()[i] = b' ';
            }
            _ => (),
        }
    }
    let Wire(Value::Object(m)) = serde_json::from_slice(&record).map_err(|_| "E_FRAME")? else {
        return Err("E_SCHEMA");
    };
    parse(&m)
}

#[derive(Default)]
pub struct Stream {
    buf: Vec<u8>,
    overflow: bool,
}

impl Stream {
    pub fn feed(&mut self, chunk: &[u8], mut receive: impl FnMut(Result<Frame>)) {
        for &b in chunk {
            if b == b'\n' {
                receive(if self.overflow {
                    Err("E_LIMIT")
                } else {
                    decode(&self.buf)
                });
                self.buf.clear();
                self.overflow = false;
            } else if self.buf.len() < 65536 || (self.buf.len() == 65536 && b == b'\r') {
                self.buf.push(b);
            } else {
                self.overflow = true;
            }
        }
    }

    /// Require a complete final record.
    /// # Errors
    /// Reports an unterminated record.
    pub fn finish(self) -> Result<()> {
        if self.overflow {
            Err("E_LIMIT")
        } else if self.buf.is_empty() {
            Ok(())
        } else {
            Err("E_FRAME")
        }
    }
}

#[must_use]
pub fn json(v: &Value) -> serde_json::Value {
    match v {
        Value::Text(s) => s.clone().into(),
        Value::Number(n) => (*n).into(),
        Value::Flag(b) => (*b).into(),
        Value::List(xs) => xs.iter().map(json).collect(),
        Value::Object(m) => m.iter().map(|(k, x)| (k.clone(), json(x))).collect(),
    }
}

#[cfg(feature = "web")]
pub mod post;
#[cfg(all(feature = "studio", not(feature = "industrial")))]
pub mod studio;
#[cfg(feature = "web")]
pub mod web;
