//! The test signals of EBU Tech 3341 and 3342, with the tolerances they allow.
//!
//! Signals that this crate has no use for are left out: the one with five speakers, the
//! ones for live meters, and the recordings, which can't be made here.

#![expect(
    clippy::disallowed_methods,
    reason = "these signals only have to be close"
)]

use std::f64::consts::TAU;

use moonliner_meters::{Loudness, loudness};

/// A tone at 1 kHz from both speakers for each pair of seconds and peak level in dB.
fn tones(parts: &[(f64, f64)]) -> Vec<[f32; 2]> {
    let mut audio = Vec::new();
    for &(seconds, db) in parts {
        audio.extend(tone(1000.0, seconds, db).map(|sample| [sample; 2]));
    }
    audio
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the times are short and positive, and samples are 32-bit"
)]
fn tone(hertz: f64, seconds: f64, db: f64) -> impl Iterator<Item = f32> {
    let gain = 10_f64.powf(db / 20.0);
    (0..(seconds * 48_000.0).round() as u32)
        .map(move |i| ((TAU * hertz * f64::from(i) / 48_000.0).sin() * gain) as f32)
}

const NO_SOUND: f64 = f64::NEG_INFINITY;

#[track_caller]
fn assert_near(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "expected {expected}, got {actual}"
    );
}

#[track_caller]
fn assert_all_near(levels: &[f64], expected: f64) {
    assert!(!levels.is_empty());
    for &level in levels {
        assert_near(level, expected, 0.1);
    }
}

fn highest(levels: &[f64]) -> f64 {
    levels.iter().copied().fold(NO_SOUND, f64::max)
}

#[test]
fn reads_a_steady_tone() {
    // Cases 1 and 2.
    for db in [-23.0, -33.0] {
        let measured = loudness(&tones(&[(20.0, db)]));
        assert_near(measured.integrated.unwrap(), db, 0.1);
        assert_all_near(&measured.momentary, db);
        assert_all_near(&measured.short_term, db);
        // One window for every 10 milliseconds that it can start at.
        assert_eq!(measured.momentary.len(), 1961);
        assert_eq!(measured.short_term.len(), 1701);
    }
}

#[test]
fn leaves_quiet_passages_out_of_the_whole() {
    // Cases 3, 4 and 5.
    let (quiet, silent) = ((10.0, -36.0), (10.0, -72.0));
    for parts in [
        vec![quiet, (60.0, -23.0), quiet],
        vec![silent, quiet, (60.0, -23.0), quiet, silent],
        vec![(20.0, -26.0), (20.1, -20.0), (20.0, -26.0)],
    ] {
        let measured = loudness(&tones(&parts));
        assert_near(measured.integrated.unwrap(), -23.0, 0.1);
    }
}

#[test]
fn averages_bursts() {
    // Case 9, then case 12.
    let bursts = [(1.34, -20.0), (1.66, -30.0)].repeat(5);
    assert_all_near(&loudness(&tones(&bursts)).short_term, -23.0);
    let bursts = [(0.18, -20.0), (0.22, -30.0)].repeat(25);
    assert_all_near(&loudness(&tones(&bursts)).momentary, -23.0);
}

#[test]
fn finds_the_loudest_moment_wherever_it_starts() {
    // Case 10, then case 13.
    for i in 0..20 {
        let burst = |silence: f64, length| {
            loudness(&tones(&[
                (silence * f64::from(i), NO_SOUND),
                (length, -23.0),
                (1.0, NO_SOUND),
            ]))
        };
        assert_near(highest(&burst(0.15, 3.0).short_term), -23.0, 0.1);
        assert_near(highest(&burst(0.02, 0.4).momentary), -23.0, 0.1);
    }
}

#[test]
fn measures_the_range() {
    // Cases 1 to 4 of Tech 3342.
    for (levels, expected) in [
        (vec![-20.0, -30.0], 10.0),
        (vec![-20.0, -15.0], 5.0),
        (vec![-40.0, -20.0], 20.0),
        (vec![-50.0, -35.0, -20.0, -35.0, -50.0], 15.0),
    ] {
        let parts: Vec<_> = levels.into_iter().map(|db| (20.0, db)).collect();
        let measured = loudness(&tones(&parts));
        assert_near(measured.range.unwrap(), expected, 1.0);
    }
    // With only two windows, the range is the distance between them. A burst of 10 dB
    // more in 0.1 of its 3 seconds adds 1.14 dB to the second.
    let two = loudness(&tones(&[(3.0, -23.0), (0.1, -13.0)]));
    assert_near(two.range.unwrap(), 1.14, 0.05);
}

#[test]
fn weighs_low_and_high_sounds_as_the_ear_does() {
    // BS.1770 gives the first number. A full tone from one speaker is at -3.01 dB.
    // Its filters take 6 dB from 38 Hz and add 4 dB to the highest sounds, where they
    // add 0.69 dB to 997 Hz.
    for (hertz, expected) in [(997.0, -3.01), (38.0, -9.7), (15_000.0, 0.3)] {
        let left: Vec<_> = tone(hertz, 5.0, 0.0).map(|sample| [sample, 0.0]).collect();
        let right: Vec<_> = left.iter().map(|&[left, right]| [right, left]).collect();
        for audio in [left, right] {
            assert_near(loudness(&audio).integrated.unwrap(), expected, 0.1);
        }
    }
}

#[test]
fn has_no_loudness_without_sound() {
    let silence = loudness(&tones(&[(4.0, NO_SOUND)]));
    assert_eq!((silence.integrated, silence.range), (None, None));
    assert!(silence.short_term.iter().all(|&level| level == NO_SOUND));

    let short = loudness(&tones(&[(0.39, 0.0)]));
    let nothing = Loudness {
        integrated: None,
        range: None,
        momentary: Vec::new(),
        short_term: Vec::new(),
    };
    assert_eq!(short, nothing);
}
