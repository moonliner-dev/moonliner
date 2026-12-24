//! Prints the JSON Schema of the score format.
//!
//! `bun run generate` turns it into the TypeScript types in `packages/core`.

fn main() -> Result<(), serde_json::Error> {
    let schema = schemars::schema_for!(moonliner_score::Score);
    println!("{}", serde_json::to_string_pretty(&schema)?);
    Ok(())
}
