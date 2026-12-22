#![forbid(unsafe_code)]
use noka::{Stream, decode, html};
use noka_core::{Change, Frame, Map, Session, Value};
use noka_html::Options;
use std::collections::{BTreeMap, BTreeSet};

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    fn range(&mut self, max: usize) -> usize {
        usize::try_from(self.next() % u64::try_from(max).unwrap()).unwrap()
    }
}

fn leaf_node(id: &str, kind_idx: usize, rng: &mut Rng) -> Map {
    match kind_idx % 8 {
        0 => Map::from([
            ("id".into(), Value::Text(id.into())),
            ("type".into(), Value::Text("metric".into())),
            ("label".into(), Value::Text(format!("Metric {id}"))),
            (
                "value".into(),
                Value::Number(i64::try_from(rng.range(1000)).unwrap() - 500),
            ),
            ("unit".into(), Value::Text("kPa".into())),
        ]),
        1 => Map::from([
            ("id".into(), Value::Text(id.into())),
            ("type".into(), Value::Text("input".into())),
            ("label".into(), Value::Text(format!("Input {id}"))),
            ("value".into(), Value::Text(String::new())),
            ("placeholder".into(), Value::Text("Type here".into())),
        ]),
        2 => Map::from([
            ("id".into(), Value::Text(id.into())),
            ("type".into(), Value::Text("checkbox".into())),
            ("label".into(), Value::Text(format!("Check {id}"))),
            ("value".into(), Value::Flag(rng.range(2) == 1)),
        ]),
        3 => Map::from([
            ("id".into(), Value::Text(id.into())),
            ("type".into(), Value::Text("select".into())),
            ("label".into(), Value::Text(format!("Select {id}"))),
            (
                "items".into(),
                Value::List(vec![Value::Text("a".into()), Value::Text("b".into())]),
            ),
            ("value".into(), Value::Text("a".into())),
        ]),
        4 => Map::from([
            ("id".into(), Value::Text(id.into())),
            ("type".into(), Value::Text("button".into())),
            ("label".into(), Value::Text(format!("Act {id}"))),
            ("action".into(), Value::Text("do_step".into())),
            ("object".into(), Value::Text(id.into())),
        ]),
        5 => Map::from([
            ("id".into(), Value::Text(id.into())),
            ("type".into(), Value::Text("table".into())),
            ("label".into(), Value::Text(format!("Table {id}"))),
            (
                "columns".into(),
                Value::List(vec![
                    Value::Text("Col A".into()),
                    Value::Text("Col B".into()),
                ]),
            ),
            (
                "rows".into(),
                Value::List(vec![Value::List(vec![
                    Value::Text("v1".into()),
                    Value::Text("v2".into()),
                ])]),
            ),
        ]),
        6 => Map::from([
            ("id".into(), Value::Text(id.into())),
            ("type".into(), Value::Text("bar".into())),
            ("label".into(), Value::Text(format!("Bar {id}"))),
            (
                "labels".into(),
                Value::List(vec![Value::Text("X".into()), Value::Text("Y".into())]),
            ),
            (
                "items".into(),
                Value::List(vec![Value::Number(-5), Value::Number(12)]),
            ),
            ("unit".into(), Value::Text("dB".into())),
        ]),
        _ => Map::from([
            ("id".into(), Value::Text(id.into())),
            ("type".into(), Value::Text("text".into())),
            ("label".into(), Value::Text(format!("Note {id}"))),
        ]),
    }
}

fn run_random_step(
    s: &mut Session,
    oracle_live: &mut BTreeMap<String, String>,
    oracle_retired: &mut BTreeSet<String>,
    seq: &mut usize,
    rng: &mut Rng,
) {
    const STATES: [&str; 4] = ["ready", "loading", "empty", "error"];
    let before = s.clone();
    match rng.range(7) {
        0 | 1 => {
            *seq += 1;
            let id = format!("n{}", *seq);
            let node = leaf_node(&id, rng.range(8), rng);
            let kind = match &node["type"] {
                Value::Text(t) => t.clone(),
                _ => unreachable!(),
            };
            let frame = Frame {
                view: "prop".into(),
                rev: s.rev() + 1,
                change: Change::Append("root".into(), node),
            };
            assert_eq!(s.apply(frame, false), Ok(before.rev() + 1));
            oracle_live.insert(id.clone(), kind);
            if let Some(loc) = s.local(&id) {
                loc.dirty = Some(format!("draft_{}", *seq));
            }
        }
        2 => {
            let ids: Vec<String> = oracle_live.keys().cloned().collect();
            let target = &ids[rng.range(ids.len())];
            let st = STATES[rng.range(STATES.len())];
            let frame = Frame {
                view: "prop".into(),
                rev: s.rev() + 1,
                change: Change::Set(
                    target.clone(),
                    Map::from([("state".into(), Value::Text(st.into()))]),
                ),
            };
            assert_eq!(s.apply(frame, false), Ok(before.rev() + 1));
        }
        3 => {
            let removable: Vec<String> = oracle_live
                .keys()
                .filter(|k| k.as_str() != "root")
                .cloned()
                .collect();
            if !removable.is_empty() {
                let target = removable[rng.range(removable.len())].clone();
                let frame = Frame {
                    view: "prop".into(),
                    rev: s.rev() + 1,
                    change: Change::Remove(target.clone()),
                };
                assert_eq!(s.apply(frame, false), Ok(before.rev() + 1));
                oracle_live.remove(&target);
                oracle_retired.insert(target.clone());
                assert!(s.state(&target).is_none());
            }
        }
        4 => {
            let reuse = oracle_retired
                .iter()
                .next()
                .or_else(|| oracle_live.keys().next())
                .unwrap()
                .clone();
            let frame = Frame {
                view: "prop".into(),
                rev: s.rev() + 1,
                change: Change::Append("root".into(), leaf_node(&reuse, 0, rng)),
            };
            assert_eq!(s.apply(frame, false), Err("E_ID"));
            assert_eq!(*s, before);
        }
        5 => {
            let frame = Frame {
                view: "prop".into(),
                rev: s.rev() + 3,
                change: Change::Set(
                    "root".into(),
                    Map::from([("state".into(), Value::Text("ready".into()))]),
                ),
            };
            assert_eq!(s.apply(frame, false), Err("E_REV"));
            assert_eq!(*s, before);
        }
        _ => {
            let snap = Frame {
                view: "prop".into(),
                rev: s.rev() + 4,
                change: Change::Snapshot(
                    s.root().clone(),
                    oracle_retired.iter().cloned().collect(),
                ),
            };
            assert_eq!(s.apply(snap.clone(), false), Err("E_DENIED"));
            assert_eq!(*s, before);
            assert_eq!(s.apply(snap, true), Ok(before.rev() + 4));
        }
    }
}

#[test]
fn property_randomized_session_invariants() {
    let mut rng = Rng(0x5EED_CAFE_1234_5678);

    for trial in 0..300 {
        let mut s = Session::default();
        let mut oracle_live: BTreeMap<String, String> = BTreeMap::new();
        let mut oracle_retired: BTreeSet<String> = BTreeSet::new();
        let mut seq = 0usize;

        let init = Frame {
            view: "prop".into(),
            rev: 1,
            change: Change::Init(Map::from([
                ("id".into(), Value::Text("root".into())),
                ("type".into(), Value::Text("stack".into())),
                ("label".into(), Value::Text(format!("Trial {trial}"))),
                ("children".into(), Value::List(vec![])),
            ])),
        };
        assert_eq!(s.apply(init, false), Ok(1));
        oracle_live.insert("root".into(), "stack".into());

        for _ in 0..16 {
            run_random_step(
                &mut s,
                &mut oracle_live,
                &mut oracle_retired,
                &mut seq,
                &mut rng,
            );
            let live_set: BTreeSet<String> = s.live_ids().map(ToOwned::to_owned).collect();
            let expected_live: BTreeSet<String> = oracle_live.keys().cloned().collect();
            assert_eq!(live_set, expected_live);
            let rendered = html::render_fragment(&s, &Options::fragment(""));
            assert!(rendered.contains(&format!("data-rev='{}'", s.rev())));
        }
    }
}

#[test]
fn property_random_bytes_never_panic() {
    let mut rng = Rng(0xABCD_EF01_9876_5432);
    for _ in 0..400 {
        let len = rng.range(160) + 1;
        let bytes: Vec<u8> = (0..len).map(|_| (rng.next() & 0xFF) as u8).collect();
        let mut stream = Stream::default();
        let mut s = Session::default();
        let split = rng.range(len + 1);
        for chunk in [&bytes[..split], &bytes[split..]] {
            stream.feed(chunk, |res| {
                let before = s.clone();
                if res.and_then(|f| s.apply(f, false)).is_err() {
                    assert_eq!(s, before);
                }
            });
        }
        let _ = stream.finish();
    }
}

#[test]
fn rich_schema_validation_and_rendering() {
    let mut s = Session::default();
    for line in include_str!("../../../fixtures/rich.ndjson").lines() {
        s.apply(decode(line.as_bytes()).unwrap(), false).unwrap();
    }
    assert_eq!(s.rev(), 3);

    // Button with object but no action must be rejected.
    let bad_btn = br#"{"v":1,"view":"rich","rev":4,"op":"append","parent":"root","node":{"id":"badb","type":"button","label":"X","object":"m1"}}"#;
    assert_eq!(
        decode(bad_btn).and_then(|f| s.apply(f, false)),
        Err("E_SCHEMA")
    );

    // Table mixing items and columns must be rejected.
    let bad_tbl = br#"{"v":1,"view":"rich","rev":4,"op":"append","parent":"root","node":{"id":"badt","type":"table","label":"T","items":["a"],"columns":["C"],"rows":[["a"]]}}"#;
    assert_eq!(
        decode(bad_tbl).and_then(|f| s.apply(f, false)),
        Err("E_SCHEMA")
    );

    // Table with mismatched row width must be rejected.
    let bad_row = br#"{"v":1,"view":"rich","rev":4,"op":"append","parent":"root","node":{"id":"badr","type":"table","label":"T","columns":["A","B"],"rows":[["only_one"]]}}"#;
    assert_eq!(
        decode(bad_row).and_then(|f| s.apply(f, false)),
        Err("E_SCHEMA")
    );

    // Chart with mismatched labels length must be rejected.
    let bad_chart = br#"{"v":1,"view":"rich","rev":4,"op":"append","parent":"root","node":{"id":"badc","type":"line","label":"L","labels":["T1"],"items":[1,2]}}"#;
    assert_eq!(
        decode(bad_chart).and_then(|f| s.apply(f, false)),
        Err("E_SCHEMA")
    );

    // Denied by default vs allowlisted button rendering.
    let denied_html = html::render_fragment(&s, &Options::fragment(""));
    assert!(denied_html.contains(
        "data-noka-action='ack_item' data-noka-object='m1' data-noka-node='act' disabled"
    ));
    assert!(denied_html.contains("<summary>Metrics</summary>"));
    assert!(denied_html.contains("<th scope='col'>Name</th>"));
    assert!(denied_html.contains("ops/s"));

    let mut opts = Options::fragment("");
    opts.allowed_actions.insert("ack_item:m1".into());
    let allowed_html = html::render_fragment(&s, &opts);
    assert!(allowed_html.contains("data-noka-action='ack_item' data-noka-object='m1' data-noka-node='act'>Acknowledge</button>"));
}
