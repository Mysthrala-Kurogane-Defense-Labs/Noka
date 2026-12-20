#![forbid(unsafe_code)]
use noka_core::events::{Event, Gate, Grant, Scope};
#[test]
fn catalogue() {
    let mut s = noka_core::Session::default();
    s.apply(
        noka::decode(include_bytes!("../../../fixtures/catalogue.ndjson")).unwrap(),
        false,
    )
    .unwrap();
    let html = noka::html::render(&s, "");
    assert!(!html.contains("<script>"));
    assert!(html.contains("&lt;unsafe&gt;"));
    assert_eq!(html.matches("<svg ").count(), 2);
    assert_eq!(html.matches("<table>").count(), 3);
}
#[test]
fn mutations() {
    let mut bytes = include_bytes!("../../../fixtures/review.ndjson").to_vec();
    for i in 0..bytes.len() {
        let old = bytes[i];
        for b in [0, 10, 34, 92, 127, 255] {
            bytes[i] = b;
            let mut s = noka_core::Session::default();
            noka::Stream::default().feed(&bytes, |frame| {
                let before = s.clone();
                if frame.and_then(|m| s.apply(m, false)).is_err() {
                    assert_eq!(before, s);
                }
            });
        }
        bytes[i] = old;
    }
}
#[test]
fn grant() {
    let scope = Scope {
        principal: "user".into(),
        session: "session".into(),
        tenant: "tenant".into(),
        view: "review".into(),
        object: "count".into(),
        permission: "read".into(),
        action: "inspect".into(),
    };
    let grant = Grant {
        scope: scope.clone(),
        sensitive: true,
        validate: |s| s == "read",
    };
    let mut event = Event {
        scope,
        id: "once".into(),
        revision: 3,
        input: "read".into(),
    };
    let mut gate = Gate::default();
    let mut premature = event.clone();
    premature.revision = 0;
    assert_eq!(gate.consume(Some(&grant), premature, 0, true), Err("E_REV"));
    for field in 0..7 {
        let mut other = event.clone();
        let scoped = &mut other.scope;
        let key = match field {
            0 => &mut scoped.principal,
            1 => &mut scoped.session,
            2 => &mut scoped.tenant,
            3 => &mut scoped.view,
            4 => &mut scoped.object,
            5 => &mut scoped.permission,
            _ => &mut scoped.action,
        };
        key.push_str("_other");
        assert_eq!(gate.consume(Some(&grant), other, 3, true), Err("E_DENIED"));
    }
    assert_eq!(
        gate.consume(Some(&grant), event.clone(), 3, false),
        Err("E_DENIED")
    );
    assert_eq!(gate.consume(Some(&grant), event.clone(), 3, true), Ok(true));
    assert_eq!(
        gate.consume(Some(&grant), event.clone(), 4, true),
        Ok(false)
    );
    event.scope.tenant = "other".into();
    assert_eq!(gate.consume(Some(&grant), event, 4, true), Err("E_DENIED"));
}
