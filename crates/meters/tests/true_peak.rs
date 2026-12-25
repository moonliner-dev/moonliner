//! The true peak signals of EBU Tech 3341, with the tolerance it allows.

#![expect(
    clippy::disallowed_methods,
    reason = "these signals only have to be close"
)]

use std::f64::consts::{PI, TAU};

use moonliner_meters::true_peak;

#[track_caller]
fn assert_peak(audio: &[[f32; 2]], expected: f64) {
    let peak = true_peak(audio);
    assert!(
        (expected - 0.4..=expected + 0.2).contains(&peak),
        "expected {expected} dB, got {peak} dB"
    );
}

#[expect(clippy::cast_possible_truncation, reason = "samples are 32-bit")]
fn frame(sample: f64) -> [f32; 2] {
    [sample as f32; 2]
}

/// Fades the first and last 10 milliseconds, so that nothing but the tone has a peak.
fn fade(i: u32, length: u32) -> f64 {
    (f64::from(i.min(length - i)) / 480.0).min(1.0)
}

#[test]
fn finds_the_peak_of_a_tone_between_its_samples() {
    // Cases 15 to 19: samples in one wave, phase in degrees, level, and peak in dB.
    for (samples, phase, level, expected) in [
        (4.0, 0.0_f64, 0.5, -6.0),
        (4.0, 45.0, 0.5, -6.0),
        (6.0, 60.0, 0.5, -6.0),
        (8.0, 67.5, 0.5, -6.0),
        (4.0, 45.0, 1.41, 3.0),
    ] {
        let tone = (0..4800).map(|i| {
            let angle = TAU * f64::from(i) / samples + phase.to_radians();
            frame(angle.sin() * level * fade(i, 4800))
        });
        assert_peak(&tone.collect::<Vec<_>>(), expected);
    }
}

#[test]
fn adds_nothing_to_a_low_tone() {
    // The samples of a tone at 50 Hz are so close together that one is at the very top.
    let tone = (0..4800).map(|i| frame((TAU * f64::from(i) / 960.0).sin() * fade(i, 4800)));
    let peak = true_peak(&tone.collect::<Vec<_>>());
    assert!(peak.abs() < 0.05, "expected 0 dB, got {peak} dB");
}

#[test]
fn finds_a_short_peak_wherever_it_falls() {
    // Cases 20 to 23. The signal is made at four times the rate: a quiet tone with one
    // wave of a louder and higher one in the middle.
    let signal: Vec<f64> = (0..19_200)
        .map(|i| {
            if (9_600..9_616).contains(&i) {
                (TAU * f64::from(i - 9_600) / 16.0).sin()
            } else {
                let start = if i < 9_600 { 0 } else { 9_616 };
                0.5 * (TAU * f64::from(i - start) / 24.0).sin() * fade(i / 4, 4800)
            }
        })
        .collect();
    // A low-pass filter at 24 kHz, the most that the lower rate can hold.
    let filter: Vec<f64> = (-64..=64)
        .map(|i| {
            let x = PI * f64::from(i) / 4.0;
            let sinc = if i == 0 { 1.0 } else { x.sin() / x };
            sinc / 4.0 * (0.5 + 0.5 * (x / 16.25).cos())
        })
        .collect();
    let filtered: Vec<f64> = signal
        .windows(filter.len())
        .map(|window| window.iter().zip(&filter).map(|(a, b)| a * b).sum())
        .collect();
    for offset in 0..4 {
        let audio = filtered.iter().skip(offset).step_by(4);
        assert_peak(&audio.map(|&sample| frame(sample)).collect::<Vec<_>>(), 0.0);
    }
}

#[test]
fn looks_at_every_sample_of_both_speakers() {
    // The filter spreads a single full sample out, which takes 0.25 dB from it.
    for (at, side) in [(0, 0), (99, 0), (0, 1), (99, 1)] {
        let mut click = [[0.0; 2]; 100];
        click[at][side] = -1.0;
        assert_peak(&click, 0.0);
    }
}

#[test]
fn has_no_peak_in_silence() {
    assert!(true_peak(&[[0.0; 2]; 100]).is_infinite());
    assert!(true_peak(&[]).is_infinite());
}
