//! The chorus and the flanger.

use std::f64::consts::TAU;

use serde_json::{Value, json};

use crate::{
    measure::{amount, assert_rings_out, is_silent, peak, start, unsqueezed},
    studio::{SONG, jump, late_click, play_through, play_through_at, sine},
};

fn effect(name: &str, settings: &Value) -> Value {
    json!([{ "name": name, "settings": settings }])
}

/// Clicks show how late the second sound is at each time.
#[test]
fn moves_the_second_sound_in_slow_waves() {
    let settings = json!({
        "delaySeconds": 0.02,
        "depth": 0.5,
        "rateHz": jump(1.0, 960, 2.0),
        "width": 0.5,
        "mix": 1,
    });
    let clicks = (0..SONG).map(|i| if i % 4800 == 0 { [1.0; 2] } else { [0.0; 2] });
    let audio = play_through(&effect("chorus", &settings), clicks.collect());
    for (click, now) in audio.chunks(4800).zip(0_u32..).take(19) {
        let seconds = f64::from(now) / 10.0;
        // One wave in a second, and two from the middle of the first second on.
        let waves = seconds + (seconds - 0.5).max(0.0);
        for (side, ahead) in [0.0, 0.25].into_iter().enumerate() {
            let one_side: Vec<_> = click.iter().map(|frame| [frame[side]; 2]).collect();
            let late = f64::from(u32::try_from(start(&one_side)).unwrap());
            // By the time that the click comes out, the wave has gone on.
            let waves = waves + late / 48_000.0 * if seconds < 0.5 { 1.0 } else { 2.0 };
            let expected = 960.0 + 480.0 * libm::sin(TAU * (waves + ahead));
            assert!(
                (late - expected).abs() < 5.0,
                "{late} samples late after {seconds} s, not {expected}"
            );
        }
    }
}

/// A quarter note lasts a second at 60 beats per minute, and half as long at 120.
#[test]
fn moves_with_the_tempo() {
    for name in ["chorus", "flanger", "phaser"] {
        for (tempo, ticks) in [(60, 960), (120, 1920)] {
            let play = |settings: Value| {
                play_through_at(&json!(tempo), &effect(name, &settings), sine(440.0))
            };
            let with_tempo = play(json!({ "timing": "tempo", "cycleTicks": ticks }));
            for (one, other) in with_tempo.iter().zip(play(json!({ "rateHz": 1 }))) {
                assert!((one[1] - other[1]).abs() < 1e-9, "{name} at {tempo}");
            }
        }
    }
}

#[test]
fn starts_to_move_with_the_song() {
    // The distortion lets everything through, but needs to look ahead.
    let ahead = json!({ "name": "distortion", "settings": { "mix": 0 } });
    for name in ["chorus", "flanger", "phaser"] {
        let settings = json!({ "rateHz": 3 });
        let alone = json!({ "name": name, "settings": settings });
        let after = play_through(&json!([ahead, alone]), sine(440.0));
        let alone = play_through(&json!([alone]), sine(440.0));
        for (after, alone) in after.iter().zip(alone).take(SONG / 2) {
            assert!((after[1] - alone[1]).abs() < 1e-9, "{name}");
        }
    }
}

/// Two copies of a bass that are 12 ms apart would take each other away.
#[test]
fn keeps_the_bass_in_a_chorus() {
    let audio = play_through(&effect("chorus", &json!({})), sine(41.0));
    // Each part is a little longer than a wave.
    for wave in audio[..SONG].chunks_exact(1200) {
        assert!(peak(wave) > 0.708, "{}", peak(wave));
    }
    let settings = json!({ "mix": 1, "lowCutHz": 300 });
    let answer = play_through(&effect("chorus", &settings), vec![[1.0; 2]]);
    for hertz in [50.0, 300.0, 3000.0] {
        let ratio = unsqueezed(hertz) / unsqueezed(300.0);
        let expected = ratio / libm::hypot(1.0, ratio);
        for level in amount(&answer, hertz) {
            assert!((level - expected).abs() < 0.01, "{level} at {hertz} Hz");
        }
    }
}

/// A sound and its repeats take some frequencies away from each other. This is a comb filter,
/// whose response is known.
#[test]
fn flanges_like_a_comb() {
    for (polarity, sign) in [("positive", 1.0), ("negative", -1.0)] {
        let settings = json!({
            "delaySeconds": 0.001, "depth": 0, "feedback": 0.7, "polarity": polarity, "mix": 0.4
        });
        let answer = play_through(&effect("flanger", &settings), vec![[1.0; 2]]);
        for hertz in [250.0, 500.0, 1000.0, 1300.0, 4500.0] {
            // The repeat, as a complex number, and what it is divided by for all others.
            let (sin, cos) = libm::sincos(-TAU * hertz * 0.001);
            let (real, imaginary) = (1.0 - 0.7 * sign * cos, -0.7 * sign * sin);
            let size = real * real + imaginary * imaginary;
            let wet = [
                (cos * real + sin * imaginary) / size,
                (sin * real - cos * imaginary) / size,
            ];
            let expected = libm::hypot(0.6 + 0.4 * wet[0], 0.4 * wet[1]);
            let [level, _] = amount(&answer, hertz);
            assert!(
                (level - expected).abs() < 1e-3,
                "expected {expected}, got {level} at {hertz} Hz with {polarity} feedback"
            );
        }
    }
}

#[test]
fn does_not_click_when_a_knob_jumps() {
    for (knob, from, to) in [
        ("delaySeconds", 0.01, 0.02),
        ("depth", 0.0, 0.5),
        ("width", 0.0, 1.0),
    ] {
        // The wave is at its highest when the knob jumps.
        let mut settings = json!({ "mix": 1, "rateHz": 0.5, "depth": 0.5 });
        settings[knob] = jump(from, 960, to);
        let audio = play_through(&effect("chorus", &settings), sine(300.0));
        // The second sound can go by at up to four times the speed.
        let steepest = 4.0 * TAU * 300.0 / 48_000.0;
        for pair in audio[SONG / 8..SONG - 200].windows(2) {
            for (now, next) in pair[0].iter().zip(pair[1]) {
                assert!((next - now).abs() < steepest, "{knob} clicks");
            }
        }
    }
}

#[test]
fn keeps_the_speakers_apart_and_gets_completely_silent() {
    for name in ["chorus", "flanger"] {
        let audio = play_through(&effect(name, &json!({})), vec![[0.0, 1.0]]);
        assert!(audio.iter().all(|frame| frame[0] == 0.0), "{name}");
        assert!(peak(&audio[1..]) > 0.1, "{name}");
        assert!(is_silent(&audio[SONG - 1..]), "{name}");
    }
}

#[test]
fn rings_out_after_the_song() {
    let settings = json!({ "delaySeconds": 0.05, "depth": 0 });
    let audio = play_through(&effect("chorus", &settings), late_click());
    assert!(peak(&audio[SONG..]) > 0.4);
    let settings = json!({ "delaySeconds": 0.01, "feedback": 0.8 });
    assert_rings_out(&json!({ "name": "flanger", "settings": settings }));
}
