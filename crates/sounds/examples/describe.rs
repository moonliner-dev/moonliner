//! Prints what comes with Moonliner as JSON, and the schema of an instrument that is made of many
//! recordings.
//!
//! `bun run generate` turns it into the TypeScript types in `packages/core`.

use std::error::Error;

use moonliner_engine::{Library, Recording, Recordings};
use moonliner_sounds::Multisample;
use schemars::schema_for;
use serde_json::{from_value, json};

fn main() -> Result<(), Box<dyn Error>> {
    let library = moonliner_sounds::library();
    let sounds = json!({
        "instruments": library.describe_instruments(),
        "effects": library.describe_effects(),
        "multisample": schema_for!(Multisample),
        "recorded": recorded()?.describe_instruments()[0],
    });
    println!("{sounds:#}");
    Ok(())
}

/// A library with an instrument that is made of recordings. All of them have the same settings.
fn recorded() -> Result<Library, Box<dyn Error>> {
    let instrument: Multisample = from_value(json!({
        "name": "owner/instrument",
        "about": "An instrument that is made of many recordings. Its own description says what \
                  its usual attack, release and stops are, and which pitches it has.",
        "zones": [{ "file": "a.wav", "rootPitch": 60 }],
    }))?;
    let recordings = Recordings::from([("a.wav".to_owned(), Recording::from([[0.0; 2]]))]);
    let mut library = Library::default();
    instrument.add_to(&mut library, &recordings)?;
    Ok(library)
}
