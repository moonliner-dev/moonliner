//! The sampler.

mod loops;
mod low_pass;
mod notes;
mod phrases;
mod pitch;

use std::{f64::consts::TAU, ops::Range};

use moonliner_engine::{Frame, Recording, Recordings};
use serde_json::Value;

use crate::{
    measure::real,
    studio::{render_song, set, solo},
};

/// A recording of a second, from its level at each time in seconds. The right side is upside down.
fn recording(level: impl Fn(f64) -> f64) -> Recording {
    let times = (0..48_000_u16).map(|i| f64::from(i) / 48_000.0);
    #[expect(clippy::cast_possible_truncation, reason = "recordings are 32-bit")]
    let samples = times.map(|now| level(now) as f32);
    samples.map(|sample| [sample, -sample]).collect()
}

/// A sine wave that lasts a second and goes up and down this many times in it.
fn sine(hertz: f64) -> Recording {
    recording(|now| libm::sin(TAU * hertz * now))
}

/// Plays a recording at these notes, until all of them have ended.
fn play(recording: &Recording, settings: &Value, notes: &[Value]) -> Vec<Frame> {
    let recordings = Recordings::from([("sound".to_owned(), recording.clone())]);
    let song = solo("sampler", &set(settings, "recording", "sound"), notes);
    render_song(&moonliner_sounds::library(), &song, &recordings)
}

/// How far the left side is at most from what it should be. `expected` gets the number of each
/// frame in the range.
fn furthest(audio: &[Frame], range: Range<usize>, expected: impl Fn(f64) -> f64) -> f64 {
    let frames = range.map(|i| (audio[i][0] - expected(real(i))).abs());
    frames.fold(0.0, f64::max)
}
