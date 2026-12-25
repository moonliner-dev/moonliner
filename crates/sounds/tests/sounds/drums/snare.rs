//! The snare drum.

use serde_json::json;

use super::{at, hit};
use crate::{
    measure::{assert_within, crest, db, decay, loudest, peak, pitch_at, power, samples, share},
    studio::{TICKS, play, set},
};

/// The snares in the CC0 collections of Fugue State Audio and Sonic Pi and those of the TR-808 have
/// their body between 160 and 260 Hz, a crest factor of 9 to 18 dB, and take 40 to 240 ms to get
/// 20 dB quieter.
#[test]
fn measures_like_recorded_snares() {
    let audio = hit("snare", &json!({}), 60.0);
    assert_within(loudest(&audio, 20.0..20_000.0), 170.0..230.0);
    assert_within(share(&audio, 100.0..500.0), 0.5..0.9);
    assert_within(share(&audio, 2000.0..16_000.0), 0.1..0.4);
    assert_within(crest(&audio), 12.0..18.0);
    assert_within(decay(&audio, 20.0), 50.0..150.0);
}

/// Only the drum, and only the wires.
fn alone(part: &str) -> serde_json::Value {
    let other = if part == "body" {
        "snapLevel"
    } else {
        "bodyLevel"
    };
    json!({ other: 0, "driveDb": 0, "variation": 0, "dropSemitones": 0 })
}

#[test]
fn tunes_the_drum_by_its_knob_and_by_the_note() {
    let body = set(&set(&alone("body"), "bodyDecaySeconds", 1), "tuneHz", 200);
    for (pitch, hertz) in [(60.0, 200.0), (72.0, 400.0), (55.0, 149.83)] {
        let audio = hit("snare", &body, pitch);
        let found = loudest(&audio, 50.0..2000.0);
        assert_within(found, hertz - 1.0..hertz + 1.0);
        // The second tone is almost an octave higher.
        let second = loudest(&audio, hertz * 1.5..hertz * 4.0);
        assert_within(second / hertz, 1.97..1.99);
        let loudness = |hertz: f64| share(&audio, hertz * 0.9..hertz * 1.1).sqrt();
        assert_within(loudness(second) / loudness(hertz), 0.34..0.36);
    }
}

#[test]
fn follows_a_note_that_bends() {
    let body = set(&set(&alone("body"), "bodyDecaySeconds", 2), "tuneHz", 200);
    let mut note = at(0, 60.0);
    note["length"] = json!(TICKS);
    note["bend"] = json!({ "keys": [{ "at": 480, "value": 0 }, { "at": 960, "value": 12 }] });
    let audio = play("snare", &body, &[note]);
    let hertz = |ms: f64| loudest(&audio[samples(ms)..samples(ms + 200.0)], 100.0..700.0);
    assert_within(hertz(30.0), 195.0..205.0);
    assert_within(hertz(600.0), 395.0..405.0);
}

#[test]
fn falls_to_its_pitch() {
    let body = set(&set(&alone("body"), "bodyDecaySeconds", 1), "tuneHz", 500);
    let audio = hit("snare", &set(&body, "dropSemitones", 24), 60.0);
    // The pitch falls by 60 dB in 40 ms, from 4 times to 1 time as high. After 10 ms, 15 dB are
    // left.
    let left = 3.0 * libm::pow(10.0, -0.75);
    let expected = 500.0 * (1.0 + left);
    assert_within(pitch_at(&audio, 10.0), expected * 0.95..expected * 1.05);
    assert_within(pitch_at(&audio, 60.0), 495.0..505.0);
}

#[test]
fn lets_the_drum_and_the_wires_fade_by_themselves() {
    for (part, other) in [("body", "snap"), ("snap", "body")] {
        let settings = set(&alone(part), &format!("{part}DecaySeconds"), 1);
        let audio = hit(
            "snare",
            &set(&settings, &format!("{other}DecaySeconds"), 0.05),
            60.0,
        );
        let level = |ms: f64| power(&audio[samples(ms)..samples(ms + 100.0)]).sqrt();
        assert_within(db(level(500.0) / level(100.0)), -26.0..-22.0);
        let short = set(&settings, &format!("{part}DecaySeconds"), 0.05);
        let short = hit("snare", &short, 60.0);
        assert!(peak(&short[samples(51.0)..]) < 1e-3);
    }
}

#[test]
fn colours_the_wires() {
    for hertz in [1000.0, 3000.0] {
        let settings = set(&set(&alone("snap"), "snapHz", hertz), "snapDecaySeconds", 1);
        let audio = hit("snare", &settings, 60.0);
        // A filter of this width lets 48 % of its power through within an octave.
        assert_within(share(&audio, hertz / 2.0..hertz * 2.0), 0.43..0.6);
    }
}
