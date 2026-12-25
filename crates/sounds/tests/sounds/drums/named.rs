//! Drums that everybody knows, made with nothing but settings.
//!
//! The settings are in `tests/fixtures/drums.json`. What is measured here is what tells each of
//! these drums from the others.

use std::{collections::BTreeMap, ops::Range};

use moonliner_engine::Frame;
use serde_json::{Value, json};

use crate::{
    measure::{assert_within, crest, decay, loudest, pitch_at, samples, share},
    studio::play,
};

/// What defines a drum.
struct Target {
    name: &'static str,
    /// Its loudest frequency in hertz.
    loudest: Range<f64>,
    /// How many milliseconds it takes to get 20 dB quieter.
    decay: Range<f64>,
    /// How many decibels its peak is above its average level.
    crest: Range<f64>,
    /// A range in hertz, and how much of its power has to be in there.
    band: Range<f64>,
    share: Range<f64>,
}

/// The numbers of the 808 are around those of the public domain recordings by M. Fischer. The
/// others are within those of the CC0 collections that the tests of each drum name.
const TARGETS: [Target; 14] = [
    Target {
        name: "808 kick",
        loudest: 47.0..51.0,
        decay: 312.0..500.0,
        crest: 11.0..14.0,
        band: 20.0..120.0,
        share: 0.93..1.0,
    },
    Target {
        name: "808 bass",
        loudest: 35.7..37.7,
        decay: 990.0..1005.0,
        crest: 3.0..6.0,
        band: 100.0..500.0,
        share: 0.02..0.1,
    },
    Target {
        name: "909 kick",
        loudest: 47.0..51.0,
        decay: 200.0..350.0,
        crest: 11.0..15.0,
        band: 60.0..250.0,
        share: 0.35..0.7,
    },
    Target {
        name: "hardtekk kick",
        loudest: 53.0..58.0,
        decay: 250.0..320.0,
        crest: 3.0..8.0,
        band: 250.0..4000.0,
        share: 0.2..0.5,
    },
    Target {
        name: "909 snare",
        loudest: 180.0..200.0,
        decay: 65.0..140.0,
        crest: 14.0..18.0,
        band: 2000.0..16_000.0,
        share: 0.15..0.4,
    },
    Target {
        name: "trap snare",
        loudest: 230.0..350.0,
        decay: 90.0..170.0,
        crest: 15.0..23.0,
        band: 4000.0..16_000.0,
        share: 0.35..0.7,
    },
    Target {
        name: "house clap",
        loudest: 800.0..2500.0,
        decay: 100.0..320.0,
        crest: 14.0..20.0,
        band: 500.0..4000.0,
        share: 0.7..0.95,
    },
    Target {
        name: "808 rim",
        loudest: 1690.0..1730.0,
        decay: 5.0..20.0,
        crest: 7.0..14.0,
        band: 400.0..520.0,
        share: 0.05..0.25,
    },
    Target {
        name: "trap hat",
        loudest: 7000.0..14_000.0,
        decay: 15.0..45.0,
        crest: 14.0..21.0,
        band: 8000.0..16_000.0,
        share: 0.55..0.8,
    },
    Target {
        name: "808 open hat",
        loudest: 5500.0..9500.0,
        decay: 188.0..480.0,
        crest: 13.0..21.0,
        band: 4000.0..16_000.0,
        share: 0.85..1.0,
    },
    Target {
        name: "crash",
        loudest: 2000.0..9000.0,
        decay: 725.0..2210.0,
        crest: 13.0..25.0,
        band: 2000.0..16_000.0,
        share: 0.7..1.0,
    },
    Target {
        name: "ride",
        loudest: 2900.0..3700.0,
        decay: 580.0..1060.0,
        crest: 16.0..23.0,
        band: 2000.0..4000.0,
        share: 0.35..0.7,
    },
    Target {
        name: "808 low tom",
        loudest: 85.0..90.0,
        decay: 180.0..220.0,
        crest: 11.5..14.5,
        band: 60.0..120.0,
        share: 0.93..1.0,
    },
    Target {
        name: "tambourine",
        loudest: 4000.0..12_000.0,
        decay: 80.0..250.0,
        crest: 20.0..28.0,
        band: 4000.0..16_000.0,
        share: 0.8..1.0,
    },
];

fn fixtures() -> BTreeMap<String, Value> {
    serde_json::from_str(include_str!("../../fixtures/drums.json")).expect("the drums are listed")
}

/// Plays one note of a drum.
fn sound(drum: &Value) -> Vec<Frame> {
    let note = json!({
        "at": 0, "length": drum["length"], "pitch": drum["pitch"], "velocity": 1,
    });
    let instrument = drum["instrument"].as_str();
    let instrument = instrument.expect("the drum has an instrument");
    play(instrument, &drum["settings"], &[note])
}

#[test]
fn has_what_defines_each_drum() {
    let mut drums = fixtures();
    for target in TARGETS {
        let audio = sound(&drums.remove(target.name).expect("the drum is listed"));
        assert_within(loudest(&audio, 20.0..20_000.0), target.loudest);
        assert_within(decay(&audio, 20.0), target.decay);
        assert_within(crest(&audio), target.crest);
        assert_within(share(&audio, target.band), target.share);
    }
    assert!(drums.is_empty(), "{drums:?} aren't measured");
}

/// The pitch tells the kicks apart. After 8 ms, that of an 808 has almost arrived, and those of the
/// others still fall.
#[test]
fn lets_the_kicks_fall_as_far_as_they_should() {
    let drums = fixtures();
    let pitch = |name: &str, ms: f64| {
        let mut drum = drums[name].clone();
        drum["settings"]["clickLevel"] = json!(0);
        pitch_at(&sound(&drum), ms)
    };
    assert_within(pitch("808 kick", 40.0), 49.0..50.0);
    assert_within(pitch("909 kick", 10.0), 90.0..170.0);
    assert_within(pitch("hardtekk kick", 10.0), 400.0..700.0);
    for (name, note) in [("909 kick", 49.0), ("hardtekk kick", 55.0)] {
        assert_within(pitch(name, 200.0), note - 0.1..note + 2.0);
    }
}

/// A hardtekk kick is loud for as long as it lasts, and then it is over at once.
#[test]
fn keeps_the_hardtekk_kick_loud() {
    let drums = fixtures();
    let fall = |name: &str| {
        let audio = sound(&drums[name]);
        decay(&audio, 40.0) - decay(&audio, 10.0)
    };
    assert!(fall("hardtekk kick") < 0.4 * fall("909 kick"));
    let kick = sound(&drums["hardtekk kick"]);
    assert!(kick.len() < samples(330.0));
}
