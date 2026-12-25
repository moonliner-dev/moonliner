//! Prints what comes with Moonliner as JSON.
//!
//! `bun run generate` turns it into the TypeScript types in `packages/core`.

use serde_json::json;

fn main() {
    let library = moonliner_sounds::library();
    let sounds = json!({
        "instruments": library.describe_instruments(),
        "effects": library.describe_effects(),
    });
    println!("{sounds:#}");
}
