//! The phaser.

use std::f64::consts::PI;

use moonliner_engine::Frame;
use serde_json::{Value, json};

use crate::{
    measure::{amount, assert_fades, is_silent, peak, unsqueezed},
    studio::{SONG, jump, play_through, sine},
};

fn phaser(settings: &Value) -> Value {
    json!([{ "name": "phaser", "settings": settings }])
}

/// Each stage of an analogue phaser turns a wave back without making it quieter, by twice the
/// angle whose tangent is its frequency over that of the stage.
#[test]
fn sounds_like_the_analogue_phaser() {
    for (stages, count) in [("4", 4.0), ("6", 6.0), ("8", 8.0), ("12", 12.0)] {
        for feedback in [0.0, 0.8] {
            let settings = json!({
                "stages": stages,
                "feedback": feedback,
                "centerHz": 1000,
                "depthOctaves": 0,
                "mix": 0.4,
            });
            let answer = play_through(&phaser(&settings), vec![[1.0; 2]]);
            for hertz in [100.0, 414.0, 1000.0, 2400.0, 9000.0] {
                let angle = libm::atan(unsqueezed(hertz) / unsqueezed(1000.0));
                let (sin, cos) = libm::sincos(-2.0 * count * angle);
                // The turned wave, divided by what is left of it after the feedback.
                let (real, imaginary) = (1.0 - feedback * cos, -feedback * sin);
                let size = real * real + imaginary * imaginary;
                let across = 0.4 * (sin * real - cos * imaginary) / size;
                let along = 0.6 + 0.4 * (cos * real + sin * imaginary) / size;
                let expected = libm::hypot(along, across);
                let [level, _] = amount(&answer, hertz);
                assert!(
                    (level - expected).abs() < 1e-3,
                    "expected {expected}, got {level} at {hertz} Hz with {stages} stages"
                );
            }
        }
    }
}

#[test]
fn moves_its_gaps_up_and_down() {
    // The lower one of two gaps is where each of the four stages turns a wave by an eighth.
    // When the wave is at its highest, the stages are an octave above the center.
    let stage = libm::atan(unsqueezed(1600.0) / libm::tan(PI / 8.0)) * 48_000.0 / PI;
    let settings = json!({
        "stages": "4",
        "feedback": 0,
        "centerHz": stage / 2.0,
        "depthOctaves": 1,
        "rateHz": 1,
        "width": 1,
    });
    let audio = play_through(&phaser(&settings), sine(1600.0));
    let level = |ms: usize, side: usize| {
        let wave: Vec<Frame> = audio[ms * 48..][..60]
            .iter()
            .map(|frame| [frame[side]; 2])
            .collect();
        peak(&wave)
    };
    for (left, right) in [(250, 750), (1250, 1750)] {
        assert!(level(left, 0) < 0.01, "{}", level(left, 0));
        assert!(level(left, 1) > 0.5, "{}", level(left, 1));
        // The right speaker does the same half a wave later.
        assert!(level(right, 1) < 0.01, "{}", level(right, 1));
        assert!(level(right, 0) > 0.5, "{}", level(right, 0));
    }
}

#[test]
fn stays_calm_however_wildly_it_is_moved() {
    let settings = json!({
        "centerHz": jump(100.0, 960, 5000.0),
        "depthOctaves": 3,
        "rateHz": 10,
        "feedback": 0.9,
        "stages": "12",
    });
    let audio = play_through(&phaser(&settings), sine(200.0));
    // The feedback makes a tone up to ten times louder.
    assert!(peak(&audio) < 10.0, "{}", peak(&audio));
}

#[test]
fn keeps_the_speakers_apart_and_gets_completely_silent() {
    let audio = play_through(&phaser(&json!({})), vec![[0.0, 1.0]]);
    assert!(audio.iter().all(|frame| frame[0] == 0.0));
    assert!(peak(&audio[1..]) > 0.01);
    assert!(is_silent(&audio[SONG - 1..]));
}

/// The bass rings for the longest.
#[test]
fn rings_out_after_the_song() {
    for (stages, feedback) in [("4", 0.3), ("4", 0.9), ("12", 0.0), ("12", 0.6)] {
        let settings = json!({
            "stages": stages, "feedback": feedback, "centerHz": 100, "depthOctaves": 0
        });
        assert_fades(&play_through(&phaser(&settings), sine(30.0))[SONG..]);
    }
}
