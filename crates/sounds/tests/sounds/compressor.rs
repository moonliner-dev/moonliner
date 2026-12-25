//! The compressor.

use moonliner_engine::Frame;
use serde_json::{Value, json};

use crate::{
    measure::{assert_near, db, peak},
    studio::{SONG, levels, play_through, render, sine},
};

/// The change in decibels that a compressor makes to each sample, if the level of what goes
/// in is always the same between these samples.
fn changes(settings: &Value, input: &[(usize, f64)]) -> Vec<f64> {
    let input = levels(input);
    let effect = json!({ "name": "compressor", "settings": settings });
    let output = play_through(&json!([effect]), input.clone());
    let pairs = output.iter().zip(input);
    pairs
        .map(|(output, input)| db(output[0]) - db(input[0].into()))
        .collect()
}

#[test]
fn follows_the_curve_of_the_paper() {
    // Levels that go in and come out, from the paper's equation for a soft knee.
    let hard = [(-30.0, -30.0), (-20.0, -20.0), (-12.0, -18.0), (0.0, -15.0)];
    let soft = [
        (-26.0, -26.0),
        (-24.0, -24.0375),
        (-20.0, -20.9375),
        (-16.0, -19.0375),
        (-12.0, -18.0),
    ];
    for (knee, curve) in [(0, &hard[..]), (10, &soft[..])] {
        let settings = json!({ "thresholdDb": -20, "ratio": 4, "kneeDb": knee });
        for &(level, expected) in curve {
            let change = changes(&settings, &[(SONG, level)])[SONG / 2];
            assert_near(level + change, expected, 0.02);
        }
    }
}

/// A sound that is 20 dB over the threshold for a second, and under it before and after.
const BURST: [(usize, f64); 3] = [(12_000, -40.0), (48_000, 0.0), (36_000, -40.0)];

#[test]
fn takes_the_time_of_the_attack_and_the_release() {
    // Each time is what it takes to cover 63 % of the way, or 1 - 1/e.
    let left = 15.0 / std::f64::consts::E;
    let settings = |attack, release| {
        json!({
            "thresholdDb": -20, "ratio": 4, "kneeDb": 0,
            "attackSeconds": attack, "releaseSeconds": release,
        })
    };
    let slow_attack = changes(&settings(0.1, 0.001), &BURST);
    assert_near(slow_attack[11_999], 0.0, 0.02);
    assert_near(slow_attack[12_000 + 4799], left - 15.0, 0.02);
    assert_near(slow_attack[59_999], -15.0, 0.02);

    let slow_release = changes(&settings(0.0, 0.2), &BURST);
    assert_near(slow_release[12_000], -15.0, 0.02);
    assert_near(slow_release[59_999], -15.0, 0.02);
    assert_near(slow_release[60_000 + 9599], -left, 0.02);
}

#[test]
fn hears_how_loud_a_tone_is() {
    // Every tone passes through 0 all the time, but isn't quiet then.
    let level = db(peak(&play_tone(1000.0, 20.0)));
    assert!((level + 15.0).abs() < 0.1, "{level} dB instead of -15 dB");
}

/// What comes out of a compressor that turns a tone at full level down to -15 dB, if it hears
/// all of it.
fn play_tone(hertz: f64, low_cut: f64) -> Vec<Frame> {
    let settings = json!({
        "thresholdDb": -20, "ratio": 4, "kneeDb": 0, "sidechainLowCutHz": low_cut
    });
    let effects = json!([{ "name": "compressor", "settings": settings }]);
    play_through(&effects, sine(hertz))[SONG / 2..SONG].to_vec()
}

#[test]
fn is_deaf_to_the_bass_if_it_should_be() {
    // Four octaves below the cutoff, it hears the tone 48 dB quieter, but it comes out whole.
    let bass = db(peak(&play_tone(50.0, 800.0)));
    assert!(bass.abs() < 1e-6, "the bass comes out at {bass} dB");
    let high = db(peak(&play_tone(5000.0, 800.0)));
    assert!((high + 15.0).abs() < 0.1, "the highs come out at {high} dB");
}

#[test]
fn mixes_the_two_sounds() {
    let change = |mix| {
        let settings = json!({
            "thresholdDb": -20, "ratio": 4, "kneeDb": 0, "makeUpDb": 9, "mix": mix
        });
        changes(&settings, &[(SONG, 0.0)])[SONG / 2]
    };
    assert_near(change(0.0), 0.0, 0.02);
    // 15 dB down and 9 dB up again.
    assert_near(change(1.0), -6.0, 0.02);
    let half = f64::midpoint(1.0, libm::pow(10.0, -6.0 / 20.0));
    assert_near(change(0.5), db(half), 0.02);
}

#[test]
fn turns_both_speakers_down_together() {
    let settings = json!({ "thresholdDb": -20, "ratio": 4, "kneeDb": 0 });
    let effects = json!([{ "name": "compressor", "settings": settings }]);
    for loud in [0, 1] {
        let mut input = levels(&[(SONG, 0.0)]);
        for frame in &mut input {
            frame[1 - loud] *= 0.01;
        }
        let output = play_through(&effects, input)[SONG / 2];
        assert_near(db(output[loud]), -15.0, 0.02);
        assert_near(db(output[1 - loud]), -40.0 - 15.0, 0.02);
    }
}

#[test]
fn ducks_a_bass_under_a_kick() {
    let note =
        |at, length, pitch| json!({ "at": at, "length": length, "pitch": pitch, "velocity": 1 });
    let effect = json!({ "name": "compressor", "sidechain": "kick" });
    let bass_and_kick = |kick: Value| -> Vec<Frame> {
        render(&json!([
            {
                "id": "bass",
                "instrument": { "name": "synth", "settings": { "level": 1 } },
                "notes": [note(0, 3840, 69)],
                "channel": { "effects": [effect] },
            },
            // The compressor hears the kick, but nobody else does.
            {
                "id": "kick",
                "instrument": { "name": "synth", "settings": { "level": 1 } },
                "notes": kick,
                "channel": { "gainDb": -96 },
            },
        ]))
    };
    let level = |audio: &[Frame], ms: usize| db(peak(&audio[(ms - 10) * 48..ms * 48]));

    let ducked = bass_and_kick(json!([note(960, 480, 45)]));
    assert_near(level(&ducked, 490), 0.0, 0.02);
    // 18 dB over the usual threshold, at the usual ratio of 4.
    let under = level(&ducked, 740);
    assert!((under + 13.5).abs() < 0.5, "{under} dB under the kick");
    assert!(level(&ducked, 1990) > -0.1, "it comes back");

    let alone = bass_and_kick(json!([]));
    assert_near(level(&alone, 740), 0.0, 0.02);
}
