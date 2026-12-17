//! Pipe source in to inspect the exact events or supply a frontend test fixture.
use std::io::{self, Read};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut src = String::new();
    io::stdin().read_to_string(&mut src)?;
    if std::env::args().nth(1).as_deref() == Some("--change") {
        let (source, stdin, change): (String, String, rust_engine::Change) =
            serde_json::from_str(&src)?;
        serde_json::to_writer(
            io::stdout(),
            &rust_engine::execute_with_change(&source, &stdin, Some(change)),
        )?;
        return Ok(());
    }
    if std::env::args().nth(1).as_deref() == Some("--input") {
        let (source, stdin) = serde_json::from_str::<(String, String)>(&src)?;
        serde_json::to_writer(
            io::stdout(),
            &rust_engine::execute_with_input(&source, &stdin),
        )?;
        return Ok(());
    }
    if std::env::args().nth(1).as_deref() == Some("--recorded") {
        serde_json::to_writer(io::stdout(), &rust_engine::execute_recorded(&src))?;
        return Ok(());
    }
    let events = rust_engine::execute(&src).map_err(|e| format!("{e:?}"))?;
    serde_json::to_writer(io::stdout(), &events)?;
    Ok(())
}
