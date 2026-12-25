//! The limiter.

use std::f64::consts::PI;

use moonliner_engine::Frame;
use serde_json::{Value, json};

use crate::{
    measure::{db, peak},
    studio::{SONG, levels, noise, play_through, sine},
};

fn limiter(settings: &Value) -> Value {
    json!([{ "name": "limiter", "settings": settings }])
}

/// How much of each sample comes out of a limiter.
fn gains(settings: &Value, input: &[[f32; 2]]) -> Vec<f64> {
    let output = play_through(&limiter(settings), input.to_vec());
    let pairs = output.iter().zip(input);
    pairs
        .map(|(output, input)| output[0] / f64::from(input[0]))
        .collect()
}

#[test]
fn never_lets_a_sample_over_the_ceiling() {
    let ceiling = json!({ "keys": [
        { "at": 0, "value": -12 }, { "at": 1920, "value": -2 }, { "at": 3840, "value": -20 }
    ] });
    let settings = json!({ "gainDb": 24, "ceilingDb": ceiling, "releaseSeconds": 0.001 });
    let output = play_through(&limiter(&settings), noise().take(SONG).collect());
    for (frame, now) in output[..SONG].iter().zip(0_u32..) {
        let way = f64::from(now) / 48_000.0;
        let ceiling = if way < 1.0 {
            10.0 * way - 12.0
        } else {
            16.0 - 18.0 * way
        };
        let over = db(peak(&[*frame])) - ceiling;
        assert!(over < 1e-9, "{over} dB over the ceiling at {now}");
    }
}

/// The true peak in decibels, measured at eight points for each sample.
fn true_peak(audio: &[Frame]) -> f64 {
    // How much the 64 samples on each side of a point count: a sinc with a Hann window.
    let weights = (1..8).map(|point| {
        let weights = (-63..=64).map(|sample| {
            let distance = f64::from(sample) - f64::from(point) / 8.0;
            let window = 0.5 + 0.5 * libm::cos(PI * distance / 64.0);
            libm::sin(PI * distance) / (PI * distance) * window
        });
        weights.collect::<Vec<_>>()
    });
    let mut highest = peak(audio);
    for weights in weights {
        for samples in audio.windows(weights.len()) {
            let pairs = samples.iter().zip(&weights);
            let point = pairs.map(|(frame, weight)| frame[0] * weight).sum::<f64>();
            highest = highest.max(point.abs());
        }
    }
    db(highest)
}

#[test]
fn keeps_true_peaks_under_the_ceiling() {
    let square = sine(997.0).into_iter();
    let square = square.map(|frame| frame.map(f32::signum));
    // Chords with a drum on every beat.
    let tones = [55.0, 220.0, 277.2, 329.6, 1760.0, 6300.0].map(sine);
    let mix = noise().take(SONG).enumerate().map(|(i, noise)| {
        let drum = 0.999_f32.powi((i % 12_000).try_into().expect("it is small"));
        let chord: f32 = tones.iter().map(|tone| tone[i][0]).sum();
        [0.2 * chord + 0.5 * drum * noise[0]; 2]
    });
    // How far each sound may go over the ceiling, as the limiter's own docs say.
    let sounds: [(&str, Vec<[f32; 2]>, f64); 3] = [
        ("noise", noise().take(SONG).collect(), 0.7),
        ("a square wave", square.collect(), 0.2),
        ("a mix", mix.collect(), 0.2),
    ];
    for (name, sound, most) in sounds {
        let output = play_through(&limiter(&json!({ "gainDb": 9 })), sound);
        let over = true_peak(&output) + 1.0;
        assert!(over < most, "{name} goes {over} dB over the ceiling");
        assert!(over > -0.1, "{name} is turned down too far: {over} dB");
    }
}

#[test]
fn leaves_a_quiet_sound_as_it_is() {
    let input = noise().take(SONG);
    let input: Vec<_> = input.map(|frame| frame.map(|s| s * 0.25)).collect();
    let output = play_through(&limiter(&json!({})), input.clone());
    let input: Vec<_> = input.iter().map(|frame| frame.map(f64::from)).collect();
    assert!(output[..SONG] == input, "it comes out changed or late");
}

/// To cut off a peak is easy to hear. A limiter turns the sound down before the peak comes,
/// and back up after it.
#[test]
fn turns_down_smoothly_before_a_peak() {
    let mut input = levels(&[(24_000, -20.0), (24_000, 0.0), (48_000, -20.0)]);
    // Peaks of a single sample, of which some are close together.
    for (at, level) in [(6000, 1.0), (6100, -0.7), (6239, 1.0), (72_000, -1.0)] {
        input[at] = [level; 2];
    }
    let settings = json!({ "ceilingDb": -12, "releaseSeconds": 0.02 });
    let gains = gains(&settings, &input);
    // It takes 4.5 ms to go down, which is 216 samples, and is twice as fast as on average at
    // the steepest.
    let steepest = (1.0 - gains.iter().copied().fold(1.0, f64::min)) / 108.0;
    for (i, pair) in gains.windows(2).enumerate() {
        let step = (pair[1] - pair[0]).abs();
        assert!(step < steepest, "it jumps by {step} at {i}");
    }
    assert!((gains[6000 - 240] - 1.0).abs() < 1e-3, "it is too early");
}

#[test]
fn is_down_in_time_when_the_ceiling_jumps() {
    let ceiling = json!({ "keys": [
        { "at": 0, "value": -12, "ease": "hold" },
        { "at": 960, "value": -6, "ease": "hold" },
        { "at": 1920, "value": -18 },
    ] });
    let settings = json!({ "ceilingDb": ceiling, "releaseSeconds": 0.02 });
    let gains = gains(&settings, &levels(&[(SONG, 0.0)]));
    let (before, after) = (db(gains[SONG / 2 - 240]), db(gains[SONG / 2]));
    assert!((before + 6.0).abs() < 1e-3, "{before} dB before the jump");
    assert!((after + 18.0).abs() < 1e-3, "{after} dB after the jump");
    // It goes from 0.5 to 0.13 in 216 samples.
    let start = SONG / 2 - 1000;
    for pair in gains[start..SONG - 1000].windows(2) {
        assert!((pair[1] - pair[0]).abs() < 0.38 / 108.0, "it jumps");
    }
}

#[test]
fn takes_the_time_of_the_release() {
    let input = levels(&[(24_000, 0.0), (72_000, -20.0)]);
    let settings = json!({ "ceilingDb": -12, "releaseSeconds": 0.2 });
    let gains = gains(&settings, &input);
    // 63 % of the way back takes the time of the release, wherever it is measured.
    let left = (1.0 - gains[25_000 + 9600]) / (1.0 - gains[25_000]);
    assert!((left - 1.0 / std::f64::consts::E).abs() < 1e-6, "{left}");
}

#[test]
fn turns_both_speakers_down_together() {
    let effects = limiter(&json!({ "ceilingDb": -20 }));
    let output = play_through(&effects, vec![[0.1, -1.0]; SONG])[SONG / 2];
    assert!((output[0] - 0.01).abs() < 1e-6, "{output:?}");
    assert!((output[1] + 0.1).abs() < 1e-6, "{output:?}");
}
