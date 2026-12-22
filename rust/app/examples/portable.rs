#![forbid(unsafe_code)]
use noka::{Stream, decode};
use noka_core::{
    Change, Frame, Session, Value,
    events::{Event, Grant, Scope},
    pool::{Identity, Pool},
};
use noka_html::Options;
use std::collections::BTreeSet;

const SEED: &[u8] = include_bytes!("../../../fixtures/review.ndjson");
const CATALOGUE: &[u8] = include_bytes!("../../../fixtures/catalogue.ndjson");
const RICH: &[u8] = include_bytes!("../../../fixtures/rich.ndjson");

fn verify_seed() {
    let mut stream = Stream::default();
    let mut session = Session::default();
    for chunk in SEED.chunks(1) {
        stream.feed(chunk, |f| {
            let frame = f.expect("valid seed frame");
            let rev = session.apply(frame, false).expect("apply seed");
            if rev == 1 {
                let local = session.local("filter").expect("filter live");
                local.dirty = Some("pump".into());
                local.focus = true;
            }
        });
    }
    assert_eq!(stream.finish(), Ok(()));
    assert_eq!(session.rev(), 3);
    assert_eq!(
        session.state("filter").and_then(|l| l.dirty.as_deref()),
        Some("pump")
    );
    assert_eq!(
        session.apply(
            decode(br#"{"v":1,"view":"review","rev":4,"op":"append","parent":"root","node":{"id":"count","type":"metric","label":"Dup","value":8}}"#).unwrap(),
            false,
        ),
        Err("E_ID")
    );
}

fn verify_rich_and_pool() {
    let mut rich = Session::default();
    let rich_frames: Vec<Frame> = std::str::from_utf8(RICH)
        .unwrap()
        .lines()
        .map(|line| decode(line.as_bytes()).unwrap())
        .collect();
    assert_eq!(rich.compose(rich_frames), Ok(3));
    let mut opts = Options::fragment("");
    assert!(noka_html::render_fragment(&rich, &opts).contains(
        "data-noka-action='ack_item' data-noka-object='m1' data-noka-node='act' disabled"
    ));
    opts.allowed_actions = BTreeSet::from(["ack_item:m1".into()]);
    let rendered = noka_html::render_fragment(&rich, &opts);
    assert!(rendered.contains("<th scope='col'>Name</th>"));
    assert!(rendered.contains("ops/s"));
    assert!(rendered.contains(
        "data-noka-action='ack_item' data-noka-object='m1' data-noka-node='act'>Acknowledge</button>"
    ));

    let mut pool = Pool::new(2, 60);
    let id = Identity {
        principal: "ops".into(),
        tenant: "t1".into(),
        session: "s1".into(),
        view: "rich".into(),
    };
    let owner = pool.open(id.clone(), 10).unwrap();
    assert_eq!(
        owner.model.apply(
            Frame {
                view: "rich".into(),
                rev: 1,
                change: Change::Init(rich.root().clone()),
            },
            false,
        ),
        Ok(1)
    );
    let scope = Scope {
        principal: "ops".into(),
        tenant: "t1".into(),
        session: "s1".into(),
        view: "rich".into(),
        object: "m1".into(),
        permission: "write".into(),
        action: "ack_item".into(),
    };
    let grant = Grant {
        scope: scope.clone(),
        sensitive: true,
        validate: |s| s == "ok",
    };
    let ev = Event {
        scope,
        id: "ev1".into(),
        revision: 1,
        input: "ok".into(),
    };
    assert_eq!(
        owner.events.consume(Some(&grant), ev.clone(), 1, false),
        Err("E_DENIED")
    );
    assert_eq!(
        owner.events.consume(Some(&grant), ev.clone(), 1, true),
        Ok(true)
    );
    assert_eq!(owner.events.consume(Some(&grant), ev, 2, true), Ok(false));
    assert_eq!(pool.resume(&id, 71).err(), Some("E_DENIED"));
    let _ = Value::Flag(true);
}

fn main() {
    verify_seed();

    let mut cat = Session::default();
    assert_eq!(cat.apply(decode(CATALOGUE).unwrap(), false), Ok(1));
    let html = noka_html::render_fragment(&cat, &Options::fragment(""));
    assert!(!html.contains("<script>"));
    assert!(html.contains("&lt;unsafe&gt;"));
    assert_eq!(html.matches("<svg ").count(), 2);
    assert_eq!(html.matches("<table>").count(), 3);

    verify_rich_and_pool();

    assert_eq!(decode(br#"{"a":1,"a":2}"#), Err("E_FRAME"));
    assert_eq!(decode(br#"{"v":2}"#), Err("E_VERSION"));
    assert_eq!(decode(&[b'['; 33]), Err("E_LIMIT"));
}
