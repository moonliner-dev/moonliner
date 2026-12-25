//! Instruments that are made of many recordings.

mod descriptions;
mod zones;

use moonliner_engine::{Frame, Library, Recording, Recordings};
use moonliner_sounds::{Multisample, MultisampleError};
use serde_json::{Value, json};

use crate::studio::{render_song, solo, with};

/// A recording of a second that stays at a level, so that the sound says what is played.
fn level(level: f32) -> Recording {
    vec![[level; 2]; 48_000].into()
}

/// An instrument with these zones and other fields.
fn describe(zones: &Value, fields: &Value) -> Multisample {
    let description = json!({ "name": "test/many", "about": "Is a test.", "zones": zones });
    serde_json::from_value(with(&description, fields)).expect("this is a description")
}

fn library(instrument: &Multisample, recordings: &Recordings) -> Result<Library, MultisampleError> {
    let mut library = Library::default();
    instrument.add_to(&mut library, recordings)?;
    Ok(library)
}

/// Plays notes until everything has rung out.
fn play(
    instrument: &Multisample,
    recordings: &Recordings,
    settings: &Value,
    notes: &[Value],
) -> Vec<Frame> {
    let library = library(instrument, recordings).expect("the description is right");
    let song = solo(&instrument.name, settings, notes);
    render_song(&library, &song, &Recordings::new())
}

/// Its time and its length are in ticks.
fn note(at: u32, length: u32, pitch: f64, velocity: f64) -> Value {
    json!({ "at": at, "length": length, "pitch": pitch, "velocity": velocity })
}
