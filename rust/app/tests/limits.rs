#![forbid(unsafe_code)]
use noka::{Stream, decode};
use noka_core::{Change, Session, Value};
#[test]
fn identity_and_limits() {
    let mut session = Session::default();
    let init=decode(br#"{"v":1,"view":"review","rev":1,"op":"init","root":{"id":"root","type":"stack","children":[{"id":"child","type":"text","label":"A"}]}}"#).unwrap();
    session.apply(init.clone(), false).unwrap();
    let snap=decode(br#"{"v":1,"view":"review","rev":9,"op":"snapshot","root":{"id":"root","type":"stack","children":[{"id":"section","type":"grid","children":[{"id":"child","type":"text","label":"A"}]}]},"retired":[]}"#).unwrap();
    assert_eq!(session.apply(snap, true), Err("E_ID"));
    let mut large = init;
    let Change::Init(ref mut tree) = large.change else {
        panic!()
    };
    tree.insert(
        "children".into(),
        Value::List(
            (0..2048)
                .map(|i| {
                    Value::Object(
                        [
                            ("id".into(), Value::Text(format!("item{i}"))),
                            ("type".into(), Value::Text("text".into())),
                            ("label".into(), Value::Text("x".into())),
                        ]
                        .into(),
                    )
                })
                .collect(),
        ),
    );
    assert_eq!(session.apply(large.clone(), false), Err("E_REV"));
    assert_eq!(Session::default().apply(large, false), Err("E_LIMIT"));
}
#[test]
fn partial() {
    let mut stream = Stream::default();
    stream.feed(&vec![0; 65537], |_| panic!());
    let mut count = 0;
    stream.feed(b"\n{", |x| {
        count += 1;
        assert_eq!(x, Err("E_LIMIT"));
    });
    assert_eq!(count, 1);
    assert_eq!(stream.finish(), Err("E_FRAME"));
}
