#![forbid(unsafe_code)]
use noka_core::Session;
#[test]
fn composition_rolls_back_and_keeps_drafts() {
    let mut s = Session::default();
    let frames: Vec<_> = include_str!("../../../examples/review.ndjson")
        .lines()
        .map(|line| noka::decode(line.as_bytes()).unwrap())
        .collect();
    s.compose(vec![frames[0].clone()]).unwrap();
    s.local("filter").unwrap().dirty = Some("pump".into());
    let old = s.clone();
    assert_eq!(
        s.compose(vec![frames[1].clone(), frames[0].clone()]),
        Err("E_REV")
    );
    assert_eq!(s, old);
    assert_eq!(s.compose(frames[1..].to_vec()), Ok(3));
    assert_eq!(s.state("filter").unwrap().dirty.as_deref(), Some("pump"));
    assert!(noka::html::render(&s, "").contains("cx='490'"));
}
#[test]
fn chart_handles_signed_values() {
    let mut s = Session::default();
    let frame=noka::decode(br#"{"v":1,"rev":1,"op":"init","view":"demo","root":{"type":"bar","id":"bars","label":"Test","items":[-4,0,4]}}"#).unwrap();
    s.compose(vec![frame]).unwrap();
    let html = noka::html::render(&s, "");
    assert!(html.contains("M5 100H495"));
    assert_eq!(html.matches("height='85'").count(), 2);
    assert!(html.contains("<title>-4</title>"));
}
