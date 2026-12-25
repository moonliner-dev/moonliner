//! How notes come and go.

use serde_json::json;

use super::{furthest, play, recording, sine};
use crate::{
    measure::{assert_near, last_sound, peak, sharpness},
    studio::{SECOND, jump, note},
};

/// Its level says how far along it is.
fn ramp() -> moonliner_engine::Recording {
    recording(|now| now)
}

#[test]
fn starts_and_stops_inside_the_recording() {
    let settings = json!({ "startSeconds": 0.25, "endSeconds": 0.75 });
    let audio = play(&ramp(), &settings, &[note(0, 1, 60.0)]);
    let level = |i: f64| (12_000.0 + i) / 48_000.0;
    // It rises within half a millisecond, and falls within the last 5.
    assert!(furthest(&audio, 24..23_760, level) < 1e-6);
    assert_near(audio[12][0], 0.125, 0.001);
    assert_near(audio[23_880][0], 0.374, 0.001);
    assert_eq!(last_sound(&audio), 23_999);
}

#[test]
fn starts_every_note_where_the_knob_is() {
    let settings = json!({ "startSeconds": jump(0.0, 960, 0.5) });
    let audio = play(&ramp(), &settings, &[note(0, 1, 60.0), note(1920, 1, 60.0)]);
    assert_near(audio[100][0], 100.0 / 48_000.0, 1e-6);
    assert_near(audio[SECOND + 100][0], 0.5 + 100.0 / 48_000.0, 1e-6);
}

#[test]
fn plays_backwards() {
    let settings = json!({ "direction": "backward", "startSeconds": 0.25, "endSeconds": 0.75 });
    let audio = play(&ramp(), &settings, &[note(0, 1, 60.0)]);
    let level = |i: f64| (35_999.0 - i) / 48_000.0;
    assert!(furthest(&audio, 24..23_760, level) < 1e-6);
    assert_eq!(last_sound(&audio), 23_999);
}

#[test]
fn is_silent_where_there_is_no_recording() {
    for settings in [
        json!({ "startSeconds": 2 }),
        json!({ "startSeconds": 0.5, "endSeconds": 0.25 }),
    ] {
        assert_near(
            peak(&play(&ramp(), &settings, &[note(0, 1920, 60.0)])),
            0.0,
            1e-9,
        );
    }
}

#[test]
fn stops_by_itself_or_with_the_note() {
    // The note lasts a quarter of a second, and may then fade.
    let stopped = json!({ "stops": "withNote", "releaseSeconds": 0.1 });
    for (settings, end) in [(json!({}), SECOND), (stopped, 12_000 + 4800)] {
        let audio = play(&recording(|_| 1.0), &settings, &[note(0, 480, 60.0)]);
        assert_eq!(last_sound(&audio), end - 1);
        // The engine works on blocks of 64 samples, and nothing goes on for longer than it has to.
        assert!(audio.len() < end + 64);
    }
}

#[test]
fn goes_through_all_stages() {
    let settings = json!({
        "stops": "withNote", "attackSeconds": 0.1, "holdSeconds": 0.1, "decaySeconds": 0.2,
        "sustain": 0.4, "releaseSeconds": 0.2, "curve": 0,
    });
    let audio = play(&recording(|_| 1.0), &settings, &[note(0, 960, 60.0)]);
    for (ms, level) in [(50, 0.5), (150, 1.0), (300, 0.7), (450, 0.4), (600, 0.2)] {
        assert_near(audio[ms * 48][0], level, 0.001);
    }
}

/// Halfway through its decay, an envelope with a curve of 1 has fallen by half of 60 dB. With a
/// curve of -1 it has only fallen by as much as that has left.
#[test]
fn falls_along_its_curve() {
    let left = (libm::pow(10.0, -1.5) - 0.001) / 0.999;
    for (curve, expected) in [(1.0, left), (0.0, 0.5), (-1.0, 1.0 - left)] {
        let settings = json!({ "decaySeconds": 0.5, "sustain": 0, "curve": curve });
        let audio = play(&recording(|_| 1.0), &settings, &[note(0, 960, 60.0)]);
        assert_near(audio[12_000][0], expected, 0.001);
    }
}

/// A long recording doesn't have to be worked out after an envelope that ends in silence.
#[test]
fn is_over_with_its_decay_if_nothing_is_left_then() {
    for stops in ["byItself", "withNote"] {
        let length = |sustain: f64| {
            let settings = json!({ "stops": stops, "decaySeconds": 0.1, "sustain": sustain });
            play(&recording(|_| 1.0), &settings, &[note(0, 480, 60.0)]).len()
        };
        // The song itself lasts for a quarter of a second.
        assert_eq!(length(0.0), 12_032);
        assert!(length(0.1) > 14_000);
    }
}

#[test]
fn plays_a_soft_note_softly_unless_it_should_not() {
    let level = |velocity: f64, amount: f64| {
        let mut soft = note(0, 1, 60.0);
        soft["velocity"] = json!(velocity);
        let settings = json!({ "velocityToLevel": amount });
        peak(&play(&recording(|_| 1.0), &settings, &[soft]))
    };
    assert_near(level(0.5, 1.0), 0.25, 1e-9);
    assert_near(level(0.5, 0.5), 0.625, 1e-9);
    assert_near(level(0.0, 0.0), 1.0, 1e-9);
}

/// A jump from silence to full level has a sharpness of 1.
#[test]
fn never_clicks() {
    let loudest = 1.0 / 24.0 + 0.001;
    let cut = json!({ "startSeconds": 0.1, "endSeconds": 0.4 });
    let released = json!({ "stops": "withNote", "releaseSeconds": 0.002, "curve": 0 });
    let jumping = json!({ "velocityToLevel": jump(0.0, 480, 1.0) });
    let mut held = cut.clone();
    held["stops"] = json!("withNote");
    for settings in [cut, held, released, jumping] {
        let mut soft = note(0, 960, 60.0);
        soft["velocity"] = json!(0.1);
        for hit in [note(0, 960, 60.0), soft] {
            // It starts and ends in silence.
            let audio = play(&sine(125.0), &settings, &[hit]);
            let sharpest = sharpness(&[&[[0.0; 2]; 2], &audio[..], &[[0.0; 2]; 2]].concat());
            assert!(sharpest < loudest, "{sharpest} with {settings}");
        }
    }
}
