//! Prints the JSON Schema of everything that programs in other languages read about a song and
//! about the sounds that it can use.
//!
//! `bun run generate` turns it into the TypeScript types in `packages/engine`.

use moonliner_engine::Description;
use moonliner_player::Times;
use moonliner_report::Report;
use schemars::{JsonSchema, generate::SchemaSettings};

/// What the engine tells, each as JSON.
#[derive(JsonSchema)]
#[expect(dead_code, reason = "only its schema is used")]
struct Told {
    report: Report,
    times: Times,
    sounds: Descriptions,
}

/// The instruments and effects that come with Moonliner.
#[derive(JsonSchema)]
#[expect(dead_code, reason = "only its schema is used")]
struct Descriptions {
    /// Every instrument, in the order of their names.
    instruments: Vec<Description>,
    /// Every effect, in the order of their names.
    effects: Vec<Description>,
}

fn main() {
    // Whoever reads JSON gets every field, even if it is null.
    let settings = SchemaSettings::draft2020_12().for_serialize();
    let schema = settings.into_generator().into_root_schema_for::<Told>();
    println!("{:#}", schema.as_value());
}
