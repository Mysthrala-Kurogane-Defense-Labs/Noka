#![forbid(unsafe_code)]
use noka_core::events::{Event, Gate, Grant, Scope};
use std::sync::Mutex;
#[test]
fn racing_retries_only_dispatch_once() {
    let gate = Mutex::new(Gate::default());
    let grant = Grant {
        scope: Scope {
            principal: "sam".into(),
            session: "reviewer".into(),
            tenant: "a".into(),
            view: "review".into(),
            object: "root".into(),
            permission: "read".into(),
            action: "inspect".into(),
        },
        sensitive: false,
        validate: |s| s == "read",
    };
    let event = Event {
        scope: grant.scope.clone(),
        revision: 1,
        id: "once".into(),
        input: "read".into(),
    };
    std::thread::scope(|scope| {
        let threads = (0..16)
            .map(|_| {
                scope.spawn(|| {
                    gate.lock()
                        .unwrap()
                        .consume(Some(&grant), event.clone(), 1, false)
                        .unwrap()
                })
            })
            .collect::<Vec<_>>();
        assert_eq!(
            threads
                .into_iter()
                .map(|t| t.join().unwrap())
                .filter(|fresh| *fresh)
                .count(),
            1
        );
    });
}
