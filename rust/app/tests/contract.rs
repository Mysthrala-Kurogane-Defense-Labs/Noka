#![forbid(unsafe_code)]
use noka::{Stream, decode, html};
use noka_core::{Change, Frame, Session, Value};

#[test]
fn retained_controls_and_disclosures() {
    let mut s = Session::default();
    s.apply(
        decode(include_bytes!("../../../fixtures/catalogue.ndjson")).unwrap(),
        false,
    )
    .unwrap();
    s.local("tabs").unwrap().expanded.insert("select".into());
    let local = s.local("select").unwrap();
    local.dirty = Some("<draft>".into());
    local.pending = Some("once".into());
    local.acknowledge("wrong");
    let rendered = html::render(&s, "");
    assert!(rendered.contains("id='tab-select' open"));
    assert!(rendered.contains("<option selected>&lt;draft&gt;</option>"));
    s.local("select").unwrap().acknowledge("once");
    assert!(!html::render(&s, "").contains("&lt;draft&gt;"));
    let frame = Frame {
        view: "catalogue".into(),
        rev: 2,
        change: Change::Remove("select".into()),
    };
    s.apply(frame, false).unwrap();
    assert!(s.state("select").is_none());
    assert!(s.state("tabs").unwrap().expanded.is_empty());
}

#[test]
fn arbitrary_split_and_isolated_state() {
    let mut first = Session::default();
    let mut other = Session::default();
    let mut stream = Stream::default();
    for chunk in include_bytes!("../../../examples/review.ndjson").chunks(1) {
        stream.feed(chunk, |f| {
            let frame = f.unwrap();
            other.apply(frame.clone(), false).unwrap();
            if first.apply(frame, false) == Ok(1) {
                let local = first.local("filter").unwrap();
                local.dirty = Some("pump".into());
                local.selection = (1, 3);
                local.focus = true;
            }
        });
    }
    stream.finish().unwrap();
    assert_eq!(first.rev(), 3);
    assert_eq!(first.root(), other.root());
    assert_eq!(first.state("filter").unwrap().selection, (1, 3));
    assert!(html::render(&first, "valve").contains("value='pump'"));
    assert!(!html::render(&other, "").contains("value='pump'"));
}

#[test]
fn model_lifetime_and_depth_are_atomic() {
    let mut s = Session::default();
    let init=decode(br#"{"v":1,"rev":1,"view":"test","op":"init","root":{"id":"root","type":"stack","children":[]}}"#).unwrap();
    s.apply(init, false).unwrap();
    let before = s.clone();
    let mut node = s.root().clone();
    for i in 0..31 {
        node = [
            ("id".into(), Value::Text(format!("n{i}"))),
            ("type".into(), Value::Text("grid".into())),
            ("children".into(), Value::List(vec![Value::Object(node)])),
        ]
        .into();
    }
    let huge = [
        ("id".into(), Value::Text("large".into())),
        ("type".into(), Value::Text("text".into())),
        ("label".into(), Value::Text("x".repeat(4_194_304))),
    ]
    .into();
    for change in [
        Change::Snapshot(
            s.root().clone(),
            (0..8192).map(|i| format!("old{i}")).collect(),
        ),
        Change::Append("root".into(), huge),
        Change::Append("root".into(), node),
    ] {
        assert_eq!(
            s.apply(
                Frame {
                    view: "test".into(),
                    rev: 2,
                    change
                },
                true
            ),
            Err("E_LIMIT")
        );
        assert_eq!(s, before);
    }
}

#[test]
fn snapshot_replay_respects_array_order() {
    let mut s = Session::default();
    let mut snapshot=decode(br#"{"v":1,"rev":7,"view":"test","op":"snapshot","root":{"id":"root","type":"stack","children":[]},"retired":["a","b"]}"#).unwrap();
    assert_eq!(s.apply(snapshot.clone(), false), Err("E_DENIED"));
    assert_eq!(s.apply(snapshot.clone(), true), Ok(7));
    assert_eq!(s.apply(snapshot.clone(), true), Ok(7));
    if let Change::Snapshot(_, ids) = &mut snapshot.change {
        ids.reverse();
    }
    assert_eq!(s.apply(snapshot, true), Err("E_REV"));
}
