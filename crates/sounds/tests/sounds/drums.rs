//! The drums.

mod clap;
mod cowbell;
mod cymbal;
mod every_drum;
mod hat;
mod kick;
mod named;
mod rim;
mod shaker;
mod snare;
mod tom;

use moonliner_engine::Frame;
use serde_json::Value;

use crate::{
    measure::samples,
    studio::{note, play, play_start},
};

/// Every drum, with the pitch at which it is usually played.
pub const DRUMS: [(&str, f64); 9] = [
    ("clap", 60.0),
    ("cowbell", 60.0),
    ("cymbal", 60.0),
    ("hat", 60.0),
    ("kick", 31.0),
    ("rim", 60.0),
    ("shaker", 60.0),
    ("snare", 60.0),
    ("tom", 45.0),
];

/// A short note at full velocity.
fn at(tick: u32, pitch: f64) -> Value {
    note(tick, 1, pitch)
}

/// One hit at full velocity, which is let go at once.
fn hit(drum: &str, settings: &Value, pitch: f64) -> Vec<Frame> {
    play(drum, settings, &[at(0, pitch)])
}

/// The first milliseconds of a hit that rings for long.
fn hit_start(ms: f64, drum: &str, settings: &Value, pitch: f64) -> Vec<Frame> {
    play_start(samples(ms), drum, settings, &[at(0, pitch)])
}
