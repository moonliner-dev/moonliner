//! Toms, and all other drums that are tuned.

use serde_json::{Value, json};

use super::hit;
use crate::{
    measure::{assert_within, crest, db, decay, peak, pitch_at, power, samples, share, windowed},
    studio::{pitch, set},
};

/// The toms of the TR-808 and those in the CC0 collections of Fugue State Audio and Sonic Pi have
/// most of their power within an octave of their pitch, a crest factor of 11 to 17 dB, and take 100
/// to 590 ms to get 20 dB quieter.
#[test]
fn measures_like_recorded_toms() {
    let audio = hit("tom", &json!({}), 45.0);
    assert_within(share(&audio, 80.0..220.0), 0.85..0.99);
    assert_within(crest(&audio), 12.0..17.0);
    assert_within(decay(&audio, 20.0), 200.0..330.0);
}

/// Nothing but the lowest tone.
fn plain() -> Value {
    json!({ "overtones": 0, "clickLevel": 0, "driveDb": 0, "variation": 0, "decaySeconds": 2 })
}

#[test]
fn falls_to_the_pitch_of_the_note() {
    let settings = set(&set(&plain(), "dropSemitones", 12), "dropSeconds", 0.4);
    let audio = hit("tom", &settings, pitch(300.0));
    // Halfway, a curve that falls by 60 dB has fallen by 30.
    let middle = 300.0 * (1.0 + libm::pow(10.0, -1.5));
    assert_within(pitch_at(&audio, 5.0), 540.0..600.0);
    assert_within(pitch_at(&audio, 200.0), middle - 2.0..middle + 2.0);
    assert_within(pitch_at(&audio, 500.0), 299.9..300.1);
}

/// The ratios are from the zeros of the Bessel functions, which say how a round skin moves.
#[test]
fn has_the_overtones_of_a_round_skin() {
    let settings = set(&set(&plain(), "overtones", 0.5), "dropSemitones", 0);
    let audio = hit("tom", &settings, pitch(500.0));
    let level = |from: f64, ratio: f64| {
        let part = windowed(&audio[samples(from)..samples(from + 170.0)]);
        let near = 500.0 * ratio - 30.0..500.0 * ratio + 30.0;
        db(share(&part, near) * power(&part)) / 2.0
    };
    let lowest = level(0.0, 1.0);
    for (ratio, part) in [(1.593, 0.35), (2.135, 0.25), (2.295, 0.2)] {
        // Each of them falls by 60 dB in 2 seconds, divided by its ratio. It has therefore fallen
        // further in the middle of the time in which it is measured.
        let fallen = 60.0 * 0.085 / 2.0 * (ratio - 1.0);
        let expected = db(part) - fallen;
        assert_within(level(0.0, ratio) - lowest, expected - 0.9..expected + 0.9);
        let later = level(500.0, ratio) - level(0.0, ratio);
        assert_within(later, -15.0 * ratio - 1.0..-15.0 * ratio + 0.5);
    }
    // More of the skin doesn't make the drum louder.
    let full = |amount: f64| peak(&hit("tom", &set(&settings, "overtones", amount), 45.0));
    assert_within(db(full(1.0) / full(0.0)), -3.0..3.0);
}
