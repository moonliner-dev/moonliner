//! Sounds that are a known distance apart.

#![expect(
    clippy::disallowed_methods,
    reason = "these signals only have to be close"
)]

use std::f64::consts::TAU;

use moonliner_meters::{Ear, Excitation, loudness, lufs};

/// Half a second of a tone from both speakers.
#[expect(clippy::cast_possible_truncation, reason = "samples are 32-bit")]
fn tone(hertz: f64, db: f64) -> Vec<[f32; 2]> {
    let gain = 10_f64.powf(db / 20.0);
    let wave = move |i| ((TAU * hertz * f64::from(i) / 48_000.0).sin() * gain) as f32;
    (0..24_000).map(|i| [wave(i); 2]).collect()
}

fn hear(ear: &Ear, audio: &[[f32; 2]]) -> Excitation {
    ear.hear(&audio[..Ear::WINDOW])
}

#[track_caller]
fn assert_near(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "expected {expected}, got {actual}"
    );
}

/// Every quarter of a semitone from 50 Hz to 12 kHz.
fn pitches() -> impl Iterator<Item = f64> {
    (0..380).map(|i| 50.0 * 2_f64.powf(f64::from(i) / 48.0))
}

#[test]
fn agrees_with_the_loudness_of_a_tone_at_any_pitch() {
    let ear = Ear::new();
    for hertz in pitches().step_by(7) {
        let audio = tone(hertz, -20.0);
        let level = lufs(ear.power(&hear(&ear, &audio), 0.0..24_000.0));
        assert_near(level, loudness(&audio).momentary[0], 0.5);
    }
}

#[test]
fn compares_a_sound_with_the_same_one_at_another_level() {
    let ear = Ear::new();
    let others = hear(&ear, &tone(1000.0, -20.0));
    for difference in [0.0, -12.0, 6.0] {
        let sound = hear(&ear, &tone(1000.0, -20.0 + difference));
        let clearance = ear.clearance(&sound, &others).unwrap();
        assert_near(clearance, difference, 1e-3);
    }
}

#[test]
fn hides_a_tone_a_semitone_from_a_louder_one_at_every_pitch() {
    // A semitone is much less than the width of a filter everywhere. The louder tone is 12 dB up,
    // and the filter around the quieter one takes at most half of that away.
    let ear = Ear::new();
    for hertz in pitches() {
        let sound = hear(&ear, &tone(hertz, -32.0));
        for semitones in [-1.0, 1.0] {
            let louder = hear(&ear, &tone(hertz * 2_f64.powf(semitones / 12.0), -20.0));
            let clearance = ear.clearance(&sound, &louder).unwrap();
            assert!(
                (-14.0..-6.0).contains(&clearance),
                "{hertz} Hz, {semitones}: {clearance}"
            );
        }
    }
}

#[test]
fn hears_a_tone_far_from_a_louder_one() {
    let ear = Ear::new();
    let sound = hear(&ear, &tone(1000.0, -40.0));
    for (hertz, is_hidden) in [(150.0, false), (3000.0, false), (1010.0, true)] {
        let clearance = ear
            .clearance(&sound, &hear(&ear, &tone(hertz, -20.0)))
            .unwrap();
        assert_eq!(clearance < -10.0, is_hidden, "{hertz} Hz: {clearance}");
        assert_eq!(clearance > 10.0, !is_hidden, "{hertz} Hz: {clearance}");
    }
}

#[test]
fn hears_nothing_below_20_hertz() {
    let ear = Ear::new();
    let tone = tone(1000.0, -20.0);
    let offset: Vec<_> = tone.iter().map(|frame| frame.map(|s| s + 0.5)).collect();
    let [tone, offset] = [tone, offset].map(|audio| ear.power(&hear(&ear, &audio), 0.0..24_000.0));
    assert_near(lufs(offset), lufs(tone), 0.1);
}

#[test]
fn has_no_answer_without_a_sound() {
    let ear = Ear::new();
    let silence = hear(&ear, &vec![[0.0; 2]; Ear::WINDOW]);
    let sound = hear(&ear, &tone(1000.0, -20.0));
    assert_eq!(ear.clearance(&silence, &sound), None);
    assert_near(ear.clearance(&sound, &silence).unwrap(), 30.0, 1e-9);
}
