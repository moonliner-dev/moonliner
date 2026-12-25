//! The synthesiser.

mod crossing;
mod envelope;
mod filters;
mod knobs;
mod layers;
mod modulation;
mod oscillators;
mod patches;
mod phrases;

use moonliner_engine::{Frame, Recordings};
use serde_json::{Value, json};

use crate::studio::{self, SECOND, pitch, render_song, solo, with};

/// A note at full velocity that is this many hertz high.
fn note(at: u32, length: u32, hertz: f64) -> Value {
    studio::note(at, length, pitch(hertz))
}

/// Plays some notes. The level is 1 unless the settings say otherwise.
fn render(settings: &Value, notes: &[Value]) -> Vec<Frame> {
    studio::play("synth", &loud(settings), notes)
}

fn loud(settings: &Value) -> Value {
    with(&json!({ "level": 1 }), settings)
}

/// The same at another tempo.
fn render_at(tempo: &Value, settings: &Value, notes: &[Value]) -> Vec<Frame> {
    let song = with(
        &solo("synth", &loud(settings), notes),
        &json!({ "tempo": tempo }),
    );
    render_song(&moonliner_sounds::library(), &song, &Recordings::new())
}

/// One note of a second, without what comes after it.
fn play(settings: &Value, hertz: f64) -> Vec<Frame> {
    let mut audio = render(settings, &[note(0, 1920, hertz)]);
    audio.truncate(SECOND);
    audio
}
