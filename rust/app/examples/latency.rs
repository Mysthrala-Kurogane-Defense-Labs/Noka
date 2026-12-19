#![forbid(unsafe_code)]
use std::time::Instant;
fn main() {
    let frames = include_str!("../../../fixtures/review.ndjson")
        .lines()
        .map(|l| noka::decode(l.as_bytes()).unwrap())
        .collect::<Vec<_>>();
    let mut s = noka_core::Session::default();
    for f in frames {
        s.apply(f, false).unwrap();
    }
    let mut samples = Vec::new();
    for i in 0..1000 {
        let mut lines = Vec::new();
        for rev in (4 + i * 100)..(104 + i * 100) {
            let line = format!(
                r#"{{"v":1,"view":"review","rev":{rev},"op":"set","id":"count","props":{{"value":{rev}}}}}"#
            );
            lines.push(line);
        }
        let start = Instant::now();
        for line in lines {
            s.apply(noka::decode(line.as_bytes()).unwrap(), false)
                .unwrap();
        }
        samples.push(start.elapsed().as_nanos() / 100);
    }
    samples.sort_unstable();
    println!(
        "1000 x 100 decode+set ns/op p50={} p95={}",
        samples[499], samples[949]
    );
}
