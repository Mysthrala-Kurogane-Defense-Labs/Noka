#![forbid(unsafe_code)]
use noka_core::{Change, Frame, Map, Session, Value};
fn main() {
    let root = Map::from([
        ("id".into(), Value::Text("root".into())),
        ("type".into(), Value::Text("metric".into())),
        ("label".into(), Value::Text("Pending".into())),
        ("value".into(), Value::Number(3)),
    ]);
    let mut s = Session::default();
    for (rev, change) in [
        (1, Change::Init(root)),
        (
            2,
            Change::Set(
                "root".into(),
                Map::from([("value".into(), Value::Number(2))]),
            ),
        ),
    ] {
        assert_eq!(
            s.apply(
                Frame {
                    view: "review".into(),
                    rev,
                    change
                },
                false
            ),
            Ok(rev)
        );
    }
    assert_eq!(s.root()["value"], Value::Number(2));
}
