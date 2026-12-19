#![forbid(unsafe_code)]
use noka::{Stream, decode, json};
use noka_core::{Session, Value};
const SEED: &str = include_str!("../../../fixtures/review.ndjson");
#[test]
fn splits() {
    let expected: serde_json::Value =
        serde_json::from_str(include_str!("../../../fixtures/review.expected.json")).unwrap();
    let bad = decode(expected["reject"]["frame"].to_string().as_bytes()).unwrap();
    for bytes in [
        SEED.to_owned(),
        SEED.replace("Filter", "ノカ"),
        SEED.replace('\n', "\r\n"),
    ] {
        for i in 0..=bytes.len() {
            let mut stream = Stream::default();
            let mut s = Session::default();
            let (a, b) = bytes.as_bytes().split_at(i);
            for chunk in [a, b] {
                stream.feed(chunk, |f| {
                    let frame = f.unwrap();
                    if s.apply(frame.clone(), false) == Ok(1) {
                        let local = s.local("filter").unwrap();
                        local.dirty = Some("pump".into());
                        local.focus = true;
                    }
                    assert_eq!(s.apply(frame.clone(), false), Ok(frame.rev));
                });
            }
            stream.finish().unwrap();
            assert_eq!(s.rev(), 3);
            let local = s.state("filter").unwrap();
            assert_eq!(local.dirty.as_deref(), Some("pump"));
            assert!(local.focus);
            assert_eq!(
                json(&Value::Object(s.root().clone()))["children"][1]["value"],
                2
            );
            let before = s.clone();
            assert_eq!(s.apply(bad.clone(), false), Err("E_ID"));
            assert_eq!(s, before);
        }
    }
}
#[test]
fn invalid() {
    for b in [
        &[255u8][..],
        br#"{"a":1,"a":2}"#,
        br#"{"a":1.0}"#,
        br#"{"a":"\uD800"}"#,
        br#"{"a":9007199254740992}"#,
    ] {
        assert_eq!(decode(b), Err("E_FRAME"));
    }
    assert_eq!(decode(&[b'['; 33]), Err("E_LIMIT"));
    assert_eq!(decode(&vec![0; 65537]), Err("E_LIMIT"));
}
#[test]
fn recovery() {
    let mut s = Session::default();
    for line in SEED.lines() {
        s.apply(decode(line.as_bytes()).unwrap(), false).unwrap();
    }
    let mut other = s.clone();
    s.local("filter").unwrap().dirty = Some("pump".into());
    assert!(other.local("filter").unwrap().dirty.is_none());
    for (frame, code) in [
        (
            r#"{"v":2,"view":"review","rev":4,"op":"remove","id":"filter"}"#,
            "E_VERSION",
        ),
        (
            r#"{"v":1,"view":"review","rev":5,"op":"remove","id":"filter"}"#,
            "E_REV",
        ),
        (
            r#"{"v":1,"view":"review","rev":4,"op":"remove","id":"missing"}"#,
            "E_PARENT",
        ),
    ] {
        assert_eq!(
            decode(frame.as_bytes()).and_then(|f| s.apply(f, false)),
            Err(code)
        );
    }
    let snap=decode(br#"{"v":1,"view":"review","rev":7,"op":"snapshot","root":{"id":"root","type":"stack","children":[{"id":"filter","type":"input","label":"A","value":"server"}]},"retired":["count"]}"#).unwrap();
    assert_eq!(s.apply(snap.clone(), false), Err("E_DENIED"));
    s.apply(snap, true).unwrap();
    assert_eq!(s.state("filter").unwrap().dirty.as_deref(), Some("pump"));
    s.apply(
        decode(br#"{"v":1,"view":"review","rev":8,"op":"remove","id":"filter"}"#).unwrap(),
        false,
    )
    .unwrap();
    assert!(s.state("filter").is_none());
}
