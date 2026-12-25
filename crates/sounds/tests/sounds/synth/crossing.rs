//! What oscillator b does to oscillator a.

use std::f64::consts::{PI, TAU};

use serde_json::{Value, json};

use super::{note, play, render};
use crate::{
    measure::{assert_near, impurity, share, sharpness, spectrum, whole_turns, windowed},
    studio::{QUARTER, jump, with},
};

/// By now, the filter that takes away what stays at one side is at rest.
const START: usize = 20_000;

/// The tones that a modulated sine has are Bessel functions. These values at 2 are from the
/// tables of M. Abramowitz and I. A. Stegun.
#[test]
fn modulates_the_frequency_as_the_theory_says() {
    // Oscillator b is three octaves below a.
    let settings = json!({ "fmAmount": 2.0 / TAU, "bSemitones": -36 });
    let (a, b) = (152, 19);
    let spectrum = spectrum(&play(&settings, whole_turns(a)), START);
    for (n, level) in [
        (0, 0.223_891),
        (1, 0.576_725),
        (2, 0.352_834),
        (3, 0.128_943),
    ] {
        assert_near(spectrum[a + n * b], level, 1e-3);
        assert_near(spectrum[a - n * b], level, 1e-3);
    }
}

/// Two tones that are multiplied become two others, at the sum and at the difference.
#[test]
fn multiplies_both_oscillators() {
    let (a, b) = (152, 19);
    for (amount, original, others) in [(1.0, 0.0, 0.5), (0.4, 0.6, 0.2)] {
        let settings = json!({ "ringAmount": amount, "bSemitones": -36 });
        let spectrum = spectrum(&play(&settings, whole_turns(a)), START);
        assert_near(spectrum[a], original, 1e-3);
        assert_near(spectrum[a + b], others, 1e-3);
        assert_near(spectrum[a - b], others, 1e-3);
    }
}

#[test]
fn starts_the_wave_again_with_every_turn_of_the_other() {
    let semitones = 16.3;
    let ratio = libm::exp2(semitones / 12.0);
    let turns = 19;
    let settings = json!({ "sync": "on", "aSemitones": semitones, "aStart": "same" });
    let spectrum = spectrum(&play(&settings, whole_turns(turns)), START);
    for k in 1..60_u16 {
        // The harmonic of a sine that is cut off after a part of a turn, by adding up its parts.
        let (mut real, mut imaginary) = (0.0, 0.0);
        for part in 0..4000_u16 {
            let way = (f64::from(part) + 0.5) / 4000.0;
            let height = libm::sin(TAU * ratio * way) / 2000.0;
            let (sin, cos) = libm::sincos(TAU * f64::from(k) * way);
            real += height * cos;
            imaginary += height * sin;
        }
        let expected = libm::hypot(real, imaginary);
        assert_near(spectrum[usize::from(k) * turns], expected, 1e-3);
    }
}

#[test]
fn has_no_tones_that_do_not_belong_to_the_note() {
    let sounds = [
        json!({ "fmAmount": 0.5, "aPosition": 2.0 / 3.0 }),
        json!({ "fmAmount": 1, "bPosition": 1.0 / 3.0, "bSemitones": 12 }),
        json!({ "ringAmount": 1, "aPosition": 2.0 / 3.0, "bPosition": 1, "bSemitones": 12 }),
        json!({ "sync": "on", "aPosition": 0, "aSemitones": 7.3 }),
        json!({ "sync": "on", "aPosition": 2.0 / 3.0, "aSemitones": 19.1 }),
    ];
    for settings in sounds {
        for turns in [39, 171, 599] {
            let audio = play(&settings, whole_turns(turns));
            let impurity = impurity(&audio, START, turns);
            assert!(
                impurity < -80.0,
                "{impurity} dB at {turns} turns with {settings}"
            );
        }
    }
}

/// Where the two oscillators are next to each other changes the tone, so they always start in the
/// same way.
#[test]
fn has_the_same_tone_in_every_note() {
    for settings in [
        json!({ "fmAmount": 0.3 }),
        json!({ "ringAmount": 1, "bSemitones": 12 }),
    ] {
        let notes = [note(0, 480, 100.0), note(960, 480, 100.0)];
        let audio = render(&settings, &notes);
        assert_eq!(audio[..QUARTER / 2], audio[QUARTER..][..QUARTER / 2]);
    }
}

/// Pushing a wave by one of the same pitch also moves all of it to one side.
#[test]
fn stays_in_the_middle_of_the_speaker() {
    for settings in [
        json!({ "fmAmount": 0.3, "bPhase": 0.25 }),
        json!({ "ringAmount": 1 }),
    ] {
        let audio = play(&settings, whole_turns(39));
        let middle = spectrum(&audio, START)[0] / 2.0;
        assert!(middle < 1e-3, "{middle} with {settings}");
    }
}

/// Voices that drift apart beat against the other oscillator, too slowly to be heard.
#[test]
fn does_not_wobble_below_what_can_be_heard() {
    for settings in [json!({ "fmAmount": 0.3 }), json!({ "ringAmount": 1 })] {
        let voices = json!({ "aUnison": 7, "aDetuneCents": 60 });
        let mut audio = play(&with(&settings, &voices), 110.0);
        let slow = share(&windowed(&audio.split_off(START)), 0.0..12.0);
        assert!(slow < 0.002, "{slow} with {settings}");
    }
}

#[test]
fn lets_the_other_be_heard_as_well() {
    let settings = json!({ "ringAmount": 1, "bLevel": 0.5, "bSemitones": -36 });
    let spectrum = spectrum(&play(&settings, whole_turns(152)), START);
    assert_near(spectrum[19], 0.5, 1e-3);
}

#[test]
fn never_clicks_when_a_knob_jumps() {
    for (name, from, to) in [("fmAmount", 0.0, 0.3), ("ringAmount", 1.0, 0.0)] {
        let settings = json!({ name: jump(from, 960, to), "aStart": "same", "bStart": "same" });
        let audio = play(&with(&settings, &json!({ "bSemitones": -12 })), 100.0);
        // The wave pushed at full strength is steeper than the wave alone.
        let steepest = TAU * 100.0 / 48_000.0 * (1.0 + 2.0 * PI * to);
        assert!(
            sharpness(&audio[START..]) < 0.03 + steepest * steepest,
            "{name}"
        );
    }
}

#[test]
fn hears_one_voice_that_is_in_tune() {
    let settings = |more: Value| with(&json!({ "ringAmount": 1, "bSemitones": -36 }), &more);
    let many = json!({ "bUnison": 5, "bDetuneCents": 100 });
    let spectrum = spectrum(&play(&settings(many), whole_turns(152)), START);
    assert_near(spectrum[152 + 19], 0.5, 1e-3);
}
