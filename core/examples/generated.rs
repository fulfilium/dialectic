//! `cargo run --release -p dialectic --example generated -- DIR` writes the generated store into the new directory DIR,
//! to open it with the page or the command line and measure them.

#[path = "../tests/generated/mod.rs"]
mod generated;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = std::env::args().nth(1).ok_or("usage: generated DIR")?;
    let store = generated::write(dir.as_ref())?;
    println!("{} objects in {dir}", store.dag()?.held().count());
    Ok(())
}
