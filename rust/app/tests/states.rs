#![forbid(unsafe_code)]
use noka::{decode, html};
use noka_core::{Change, Frame, Session, Value};
#[test]
fn catalogue_status_transitions() {
    let mut original = Session::default();
    original
        .apply(
            decode(include_bytes!("../../../fixtures/catalogue.ndjson")).unwrap(),
            false,
        )
        .unwrap();
    original.local("input").unwrap().dirty = Some("draft".into());
    let ready = html::render(&original, "");
    assert_eq!(original.live_ids().count(), 15);
    for id in original.live_ids() {
        let mut s = original.clone();
        let kind = if id == "root" {
            "stack"
        } else if id == "layout" {
            "grid"
        } else {
            id
        };
        for state in ["loading", "empty", "error", "ready"] {
            let frame = Frame {
                view: "catalogue".into(),
                rev: s.rev() + 1,
                change: Change::Set(
                    id.into(),
                    [("state".into(), Value::Text(state.into()))].into(),
                ),
            };
            s.apply(frame, false).unwrap();
            let output = html::render(&s, "");
            if state == "ready" {
                assert_eq!(output, ready);
            } else {
                assert!(output.contains(&format!(
                    "<section id='n-{id}' class='{kind}'><p role='status'>{state}</p></section>"
                )));
                assert_eq!(output.matches("role='status'").count(), 1);
            }
            assert_eq!(s.state("input").unwrap().dirty.as_deref(), Some("draft"));
        }
    }
}
