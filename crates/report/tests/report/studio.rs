//! Short ways to write a song and to get its report.

use moonliner_engine::{Recordings, Renderer};
use moonliner_report::{Ears, Part, Report, Track};
use moonliner_score::ValidScore;
use serde_json::{Value, json};

/// Ticks in a bar of the songs here, which are at 120 beats per minute. A bar takes 2 seconds.
pub const BAR: u32 = 3840;

pub const QUARTER: u32 = 960;

/// The report of a song. It has two bars and no sections, unless these fields say otherwise.
pub fn report(fields: &Value) -> Report {
    let mut song = json!({
        "title": "Test",
        "version": 1,
        "tempo": 120,
        "meter": [{ "at": 0, "beats": 4, "unit": 4 }],
        "length": 2 * BAR,
    });
    for (name, value) in fields.as_object().expect("the fields are an object") {
        song[name] = value.clone();
    }
    let score = ValidScore::from_json(&song.to_string()).expect("the score is valid");
    let (library, recordings) = (moonliner_sounds::library(), Recordings::new());
    let mut renderer =
        Renderer::new(&score, &library, &recordings).expect("the score fits the library");
    let mut ears = Ears::new(&score, &library, &recordings).expect("the score fits the library");
    while let Some(block) = renderer.next() {
        ears.hear(&renderer, &block);
    }
    ears.report()
}

/// A track that plays these notes, each with its start, length and pitch.
pub fn track(id: &str, instrument: &str, notes: &[(u32, u32, u8)], channel: &Value) -> Value {
    let notes = notes.iter().map(
        |(at, length, pitch)| json!({ "at": at, "length": length, "pitch": pitch, "velocity": 1 }),
    );
    json!({
        "id": id,
        "instrument": { "name": instrument },
        "notes": notes.collect::<Vec<_>>(),
        "channel": channel,
    })
}

/// A track that holds one note for two bars.
pub fn held(id: &str, pitch: u8, channel: &Value) -> Value {
    track(id, "synth", &[(0, 2 * BAR, pitch)], channel)
}

pub fn find<'a>(report: &'a Report, id: &str) -> &'a Track {
    let track = report.tracks.iter().find(|track| track.id == id);
    track.expect("the song has this track")
}

/// How a track does in the first section.
pub fn first<'a>(report: &'a Report, id: &str) -> &'a Part {
    &find(report, id).sections[0]
}

#[track_caller]
pub fn assert_near(actual: Option<f64>, expected: f64, tolerance: f64) {
    let is_near = actual.is_some_and(|actual| (actual - expected).abs() <= tolerance);
    assert!(is_near, "expected {expected}, got {actual:?}");
}
