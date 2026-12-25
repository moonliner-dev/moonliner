//! Prints what comes with Moonliner as JSON, and the schema of an instrument that is made of many
//! recordings.
//!
//! `bun run generate` turns it into the TypeScript types in `packages/core`.

use moonliner_sounds::Multisample;
use schemars::schema_for;
use serde_json::json;

fn main() {
    let library = moonliner_sounds::library();
    let sounds = json!({
        "instruments": library.describe_instruments(),
        "effects": library.describe_effects(),
        "multisample": schema_for!(Multisample),
    });
    println!("{sounds:#}");
}
