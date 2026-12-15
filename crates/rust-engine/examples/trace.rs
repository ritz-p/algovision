//! Pipe source in to inspect the exact events or supply a frontend test fixture.
use std::io::{self, Read};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut src = String::new();
    io::stdin().read_to_string(&mut src)?;
    let events = rust_engine::execute(&src).map_err(|e| format!("{e:?}"))?;
    serde_json::to_writer(io::stdout(), &events)?;
    Ok(())
}
