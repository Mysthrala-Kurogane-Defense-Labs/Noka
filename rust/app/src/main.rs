#![forbid(unsafe_code)]
use noka::{Stream, json};
use noka_core::{Session, Value};
use std::io::Read;
fn main() -> std::process::ExitCode {
    match run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            std::process::ExitCode::FAILURE
        }
    }
}
fn run() -> noka_core::Result<()> {
    #[cfg(feature = "web")]
    if std::env::args().nth(1).as_deref() == Some("serve") {
        return noka::web::serve();
    }
    #[cfg(not(feature = "web"))]
    if std::env::args().nth(1).as_deref() == Some("serve") {
        return Err("serve requires --features web");
    }
    let mut stream = Stream::default();
    let mut s = Session::default();
    let mut input = std::io::stdin().lock();
    let mut buf = [0; 4096];
    loop {
        let n = input.read(&mut buf).map_err(|_| "E_FRAME")?;
        if n == 0 {
            break;
        }
        let mut status = Ok(());
        stream.feed(&buf[..n], |f| {
            if status.is_ok() {
                status = f.and_then(|m| s.apply(m, false)).map(|_| ());
            }
        });
        status?;
    }
    stream.finish()?;
    if s.rev() == 0 {
        return Err("E_FRAME");
    }
    if std::env::args().nth(1).as_deref() == Some("html") {
        println!("{}", noka::html::render(&s, ""));
    } else {
        println!(
            "{}",
            serde_json::json!({"rev":s.rev(),"root":json(&Value::Object(s.root().clone()))})
        );
    }
    Ok(())
}
