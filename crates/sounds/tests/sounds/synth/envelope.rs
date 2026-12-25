//! How notes come and go.

use moonliner_engine::Frame;
use serde_json::{Value, json};

use super::{note, play, render};
use crate::{
    measure::{assert_near, peak, sharpness},
    studio::{QUARTER, jump, slide, with},
};

/// The highest level in the 5 ms before a time, which hold more than one wave.
fn level(audio: &[Frame], ms: usize) -> f64 {
    peak(&audio[(ms - 5) * 48..ms * 48])
}

/// Plays a note for half a second in which each of these levels is reached at its time in ms.
#[track_caller]
fn assert_levels(settings: &Value, expected: &[(usize, f64)]) {
    let audio = render(settings, &[note(0, 960, 1000.0)]);
    for &(ms, expected) in expected {
        assert_near(level(&audio, ms), expected, 0.02);
    }
}

#[test]
fn goes_through_all_stages() {
    let settings = json!({
        "attackSeconds": 0.1, "holdSeconds": 0.1, "decaySeconds": 0.2, "sustain": 0.4,
        "releaseSeconds": 0.2, "curve": 0,
    });
    assert_levels(
        &settings,
        &[
            (50, 0.5),
            (100, 1.0),
            (200, 1.0),
            (300, 0.72),
            (400, 0.42),
            (500, 0.4),
            (600, 0.21),
            (700, 0.01),
        ],
    );
}

#[test]
fn falls_fast_at_first_or_at_the_end() {
    let falling = |curve: f64| json!({ "attackSeconds": 0.0005, "decaySeconds": 0.4, "sustain": 0, "curve": curve });
    // Electronic parts fall by the same ratio in the same time. Here it is a thousand times in
    // all, less what is left at the end.
    let left = |way: f64| (libm::pow(1000.0, -way) - 0.001) / 0.999;
    let way = 195.0 / 400.0;
    assert_levels(&falling(1.0), &[(200, left(way)), (450, 0.0)]);
    assert_levels(&falling(-1.0), &[(200, 1.0 - left(1.0 - way)), (450, 0.0)]);
    assert_levels(&falling(0.0), &[(200, 1.0 - way), (450, 0.0)]);
}

#[test]
fn fades_from_wherever_it_is() {
    let settings = json!({ "attackSeconds": 1, "releaseSeconds": 0.2, "curve": 0 });
    assert_levels(&settings, &[(500, 0.5), (600, 0.26), (700, 0.01)]);
}

#[test]
fn moves_with_its_knobs() {
    // The attack takes twice as long in its second half.
    let slower = json!({ "attackSeconds": jump(0.2, 192, 0.4), "sustain": slide(1.0, 960, 0.0) });
    assert_levels(&slower, &[(100, 0.5), (200, 0.75)]);
    let sinking = json!({ "decaySeconds": 0.001, "sustain": slide(1.0, 960, 0.0) });
    assert_levels(&sinking, &[(250, 0.5), (400, 0.2)]);
}

/// The engine works on blocks of audio, and a note can start anywhere in one.
#[test]
fn sounds_the_same_whenever_it_starts() {
    let settings = json!({ "aStart": "same", "attackSeconds": 0.02, "decaySeconds": 0.05 });
    let settings = with(&settings, &json!({ "sustain": 0.5 }));
    // At this tempo, a tick has 25 samples.
    let first = render(&settings, &[note(0, 960, 440.0)]);
    for tick in [1, 2] {
        let later = render(&settings, &[note(tick, 960, 440.0)]);
        let silence = 25 * tick as usize;
        assert_eq!(later[silence..][..QUARTER], first[..QUARTER]);
    }
}

#[test]
fn starts_and_ends_without_a_click() {
    let settings = json!({ "attackSeconds": 0.0005, "releaseSeconds": 0.002, "curve": 0 });
    let audio = render(&settings, &[note(0, 960, 100.0)]);
    // It rises to full level within 24 samples and falls within 96, so no step is larger than
    // this. A jump would have 1.
    assert!(sharpness(&[&[[0.0; 2]; 2], &audio[..]].concat()) < 1.0 / 24.0 + 0.001);
    assert!(sharpness(&audio[2000..]) < 1.0 / 96.0 + 0.001);
    assert_eq!(peak(&audio[QUARTER + 97..]), 0.0);
}

#[test]
fn never_clicks_when_the_sustain_jumps() {
    let settings = json!({ "decaySeconds": 0.001, "sustain": jump(1.0, 960, 0.0) });
    let audio = play(&settings, 100.0);
    assert!(sharpness(&audio[2000..]) < 0.011);
    assert_near(level(&audio, 600), 0.0, 1e-9);
}

/// Halfway through a stage, it is at 0.97 with one curve and at 0.03 with the other.
#[test]
fn never_clicks_when_the_curve_jumps() {
    let decay = json!({ "decaySeconds": 0.5, "sustain": 0, "curve": jump(-1.0, 480, 1.0) });
    let release = json!({ "releaseSeconds": 0.5, "curve": jump(-1.0, 960, 1.0) });
    // The song goes on until the last note, which nobody hears.
    let mut last = note(1440, 480, 100.0);
    last["velocity"] = json!(0);
    for (settings, length) in [(decay, 960), (release, 480)] {
        let audio = render(&settings, &[note(0, length, 100.0), last.clone()]);
        let sharpness = sharpness(&audio[2000..]);
        assert!(sharpness < 0.011, "{sharpness} with {settings}");
    }
}

/// A pluck doesn't have to be worked out for as long as its note is held.
#[test]
fn is_over_with_its_decay_if_nothing_is_left_then() {
    let tail = |sustain: Value| {
        let settings = json!({ "decaySeconds": 0.1, "releaseSeconds": 2, "sustain": sustain });
        render(&settings, &[note(0, 480, 100.0)]).len() - QUARTER / 2
    };
    assert!(tail(json!(0)) < 100);
    assert!(tail(slide(0.0, 480, 0.1)) > 3 * QUARTER);
}

#[test]
fn plays_a_soft_note_softly_unless_it_should_not() {
    let level_at = |velocity: f64, amount: f64| {
        let mut note = note(0, 960, 1000.0);
        note["velocity"] = json!(velocity);
        level(&render(&json!({ "velocityToLevel": amount }), &[note]), 400)
    };
    assert_near(level_at(0.5, 1.0), 0.25, 0.001);
    assert_near(level_at(0.0, 1.0), 0.0, 1e-9);
    assert_near(level_at(0.5, 0.5), 0.625, 0.001);
    assert_near(level_at(0.0, 0.0), 1.0, 0.001);
}
