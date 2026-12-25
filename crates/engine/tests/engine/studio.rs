//! A short way to write and render a score.

use std::collections::BTreeMap;

use moonliner_engine::{Frame, Library, Recordings, Renderer};
use moonliner_score::{Problems, ValidScore};
use serde_json::{Value, json};

use crate::stand_ins;

/// Samples in a quarter note of the songs here, which are at 120 beats per minute.
pub const QUARTER: usize = 24_000;

/// A song of four quarter notes at 120 beats per minute, with these fields added.
pub fn song(fields: &Value) -> Value {
    let mut song = json!({
        "version": 1,
        "title": "Test",
        "length": 3840,
        "tempo": 120,
        "meter": [{ "at": 0, "beats": 4, "unit": 4 }],
    });
    for (name, value) in fields.as_object().expect("the fields are an object") {
        song[name] = value.clone();
    }
    song
}

/// A track that clicks once at the start of the second quarter note.
pub fn click(id: &str, channel: &Value) -> Value {
    json!({
        "id": id,
        "instrument": { "name": "test/click" },
        "notes": [{ "at": 960, "length": 960, "pitch": 69, "velocity": 1 }],
        "channel": channel,
    })
}

/// A track that plays one long A at full level.
pub fn tone(id: &str, channel: &Value) -> Value {
    json!({
        "id": id,
        "instrument": { "name": "test/wave" },
        "notes": [{ "at": 0, "length": 3840, "pitch": 69, "velocity": 1 }],
        "channel": channel,
    })
}

pub fn renderer(song: &Value, recordings: &Recordings) -> Result<Renderer, Problems> {
    renderer_with(&stand_ins::library(), song, recordings)
}

pub fn renderer_with(
    library: &Library,
    song: &Value,
    recordings: &Recordings,
) -> Result<Renderer, Problems> {
    let score = ValidScore::from_json(&song.to_string()).expect("the score is valid");
    Renderer::new(&score, library, recordings)
}

/// The mix, and the sound of each of these tracks and buses.
pub fn render_with(
    song: &Value,
    ids: &[&str],
    recordings: &Recordings,
) -> (Vec<Frame>, BTreeMap<String, Vec<Frame>>) {
    let mut renderer = renderer(song, recordings).expect("the score fits the library");
    let mut mix = Vec::new();
    let mut sources = BTreeMap::<_, Vec<_>>::new();
    while let Some(block) = renderer.next() {
        mix.extend(block);
        for &id in ids {
            let block = renderer.source(id).expect("the song has this source");
            sources.entry(id.to_owned()).or_default().extend(block);
        }
    }
    (mix, sources)
}

pub fn render(song: &Value) -> Vec<Frame> {
    render_with(song, &[], &Recordings::new()).0
}

/// The highest level that either speaker reaches.
pub fn peak(audio: &[Frame]) -> f64 {
    audio
        .iter()
        .flatten()
        .fold(0.0, |peak, sample| sample.abs().max(peak))
}

/// The places of all frames that aren't silent.
pub fn sounding(audio: &[Frame]) -> Vec<usize> {
    let frames = audio.iter().enumerate();
    let sounding = frames.filter(|(_, frame)| **frame != [0.0; 2]);
    sounding.map(|(i, _)| i).collect()
}

#[track_caller]
pub fn assert_near(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < 0.001,
        "expected {expected}, got {actual}"
    );
}
