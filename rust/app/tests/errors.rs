#![forbid(unsafe_code)]
#[test]
fn shared_rejections() {
    let cases: serde_json::Value =
        serde_json::from_str(include_str!("../../../fixtures/errors.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let mut s = noka_core::Session::default();
        let err = noka::decode(case["input"].as_str().unwrap().as_bytes())
            .and_then(|frame| s.apply(frame, false))
            .unwrap_err();
        assert_eq!(err, case["code"].as_str().unwrap());
        assert_eq!(s.rev(), 0);
    }
}
