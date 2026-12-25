//! The distortion.

use std::f64::consts::TAU;

use moonliner_engine::Frame;
use serde_json::{Value, json};

use crate::{
    measure::{amount, assert_rings_out, db, is_silent, peak, unsqueezed},
    studio::{SONG, jump, play_through, sine, sine_at, with},
};

const SHAPES: [&str; 4] = ["soft", "tube", "hard", "fold"];

/// A distortion whose overtones aren't made softer, and that gets back the half of the drive
/// that is taken off.
fn distortion(settings: &Value) -> Value {
    let drive = settings["driveDb"].as_f64().unwrap_or(0.0);
    let open = json!({ "gainDb": drive / 2.0, "highCutHz": 20_000 });
    json!([{ "name": "distortion", "settings": with(&open, settings) }])
}

/// How loud each frequency is that goes up and down a whole number of times in a second.
fn tones(audio: &[Frame], frequencies: impl Iterator<Item = u32>) -> Vec<f64> {
    let second = &audio[SONG / 4..SONG * 3 / 4];
    let level = |hertz: u32| amount(second, f64::from(hertz))[0] / 24_000.0;
    frequencies.map(level).collect()
}

/// The height of each curve as textbooks give it.
fn curve(shape: &str, x: f64) -> f64 {
    match shape {
        "soft" => libm::tanh(x),
        "hard" => x.clamp(-1.0, 1.0),
        "fold" => libm::sin(x),
        // One half of the wave has half as much room.
        _ if x < 0.0 => libm::tanh(2.0 * x) / 2.0,
        _ => libm::tanh(x),
    }
}

/// The overtones are those of a sine wave that is bent by the curve, as its Fourier series
/// gives them.
#[test]
fn adds_the_overtones_of_its_curve() {
    for shape in SHAPES {
        // One is just above full level, and the other far above it.
        for loud in [1.5, 6.0] {
            let drive = 20.0 * libm::log10(loud / 0.8);
            let settings = json!({ "shape": shape, "driveDb": drive });
            let audio = play_through(&distortion(&settings), sine_at(200.0, 0.8));
            let heard = tones(&audio, (1..=6).map(|overtone| 200 * overtone));
            for (level, overtone) in heard.iter().zip(1_u32..) {
                let (mut real, mut imaginary) = (0.0, 0.0);
                for step in 0..10_000_u32 {
                    let turn = TAU * f64::from(step) / 10_000.0;
                    let (sin, cos) = libm::sincos(turn * f64::from(overtone));
                    let height = curve(shape, loud * libm::sin(turn));
                    real += height * cos / 5000.0;
                    imaginary += height * sin / 5000.0;
                }
                let expected = libm::hypot(real, imaginary);
                assert!(
                    (level - expected).abs() < 0.003,
                    "expected {expected}, got {level} in overtone {overtone} of {shape}, {loud} times full level"
                );
            }
        }
    }
}

/// A sound that stands still is bent by the curve as well, above and below 0.
#[test]
fn presses_each_side_by_its_own_curve() {
    for shape in SHAPES {
        for side in [1.0, -1.0_f32] {
            // This is 1.5 times full level.
            let settings = json!({ "shape": shape, "driveDb": 20.0 * libm::log10(1.5) });
            let audio = play_through(&distortion(&settings), vec![[side; 2]; 1000]);
            // Until then, the filter for such sounds has only taken away 3 percent.
            let expected = 0.97 * curve(shape, 1.5 * f64::from(side));
            for level in audio[24] {
                assert!(
                    (level - expected).abs() < 0.03,
                    "{level} from {shape}, not {expected}"
                );
            }
        }
    }
}

/// Overtones above half the sample rate must not come back as other tones.
#[test]
fn adds_no_false_tones() {
    for shape in SHAPES {
        for (hertz, drive) in [(2999, 24), (9800, 6)] {
            let settings = json!({ "shape": shape, "driveDb": drive });
            let audio = play_through(&distortion(&settings), sine_at(hertz.into(), 0.8));
            // What comes back from up to 28 kHz is above 20 kHz, where nobody hears it.
            let overtones = tones(
                &audio,
                (1..=28_000 / hertz).map(|overtone| hertz * overtone),
            );
            let right: f64 = overtones.iter().map(|level| level * level / 2.0).sum();
            let second = audio[SONG / 4..SONG * 3 / 4].iter();
            let all = second.map(|frame| frame[0] * frame[0]).sum::<f64>() / 48_000.0;
            let false_tones = db(((all - right) / all).sqrt());
            assert!(
                false_tones < -65.0,
                "{false_tones} dB at {hertz} Hz from {shape}"
            );
        }
    }
}

/// The filters around the distortion must not take away what people hear.
#[test]
fn keeps_the_highs() {
    for hertz in [10_000, 15_000, 19_000] {
        let audio = play_through(
            &distortion(&json!({ "driveDb": 0 })),
            sine_at(hertz.into(), 1e-3),
        );
        let level = tones(&audio, [hertz].into_iter())[0] / 1e-3;
        let tone = 1.0 / libm::hypot(1.0, unsqueezed(hertz.into()) / unsqueezed(20_000.0));
        // The average of two samples at four times the rate, which is less than half a decibel.
        let average = libm::cos(TAU / 2.0 * f64::from(hertz) / 192_000.0);
        assert!(
            (level - tone * average).abs() < 0.002,
            "{level} at {hertz} Hz"
        );
    }
}

#[test]
fn leaves_a_quiet_sound_as_it_is() {
    for shape in SHAPES {
        let settings = json!({ "shape": shape, "driveDb": 20, "gainDb": -6.0206 });
        let audio = play_through(&distortion(&settings), sine_at(1000.0, 1e-3));
        // The drive is a factor of 10, half of which in decibels is taken off again, and the
        // gain is a factor of a half.
        let level = tones(&audio, [1000].into_iter())[0];
        assert!(
            (level / (1e-3 * 10.0_f64.sqrt() / 2.0) - 1.0).abs() < 0.01,
            "{level} from {shape}"
        );
    }
}

#[test]
fn stays_in_time_with_the_sound_that_goes_in() {
    // If one of them was late, they would take each other away.
    let settings = json!({ "driveDb": 0, "mix": 0.5 });
    let audio = play_through(&distortion(&settings), sine_at(6000.0, 1e-3));
    let level = tones(&audio, [6000].into_iter())[0];
    assert!((level / 1e-3 - 1.0).abs() < 0.02, "{level}");
}

#[test]
fn moves_the_mix_on_the_right_sample() {
    let input = sine(1000.0);
    let settings = json!({ "mix": jump(0.0, 960, 1.0), "driveDb": 24 });
    let audio = play_through(&distortion(&settings), input.clone());
    // At 24,012 the wave is at its highest, and far louder when it is distorted.
    let is_dry = |i: usize| (audio[i][0] - f64::from(input[i][0])).abs() < 1e-9;
    assert!((0..SONG / 4).all(is_dry));
    assert!(!(SONG / 4 + 1..SONG / 4 + 9).any(is_dry));
}

#[test]
fn takes_away_what_is_above_the_cut() {
    let settings = json!({ "driveDb": 0, "highCutHz": 1000 });
    for hertz in [200, 1000, 5000] {
        let audio = play_through(&distortion(&settings), sine_at(hertz.into(), 1e-3));
        let level = tones(&audio, [hertz].into_iter())[0] / 1e-3;
        let ratio = unsqueezed(hertz.into()) / unsqueezed(1000.0);
        let expected = 1.0 / libm::hypot(1.0, ratio);
        assert!((level - expected).abs() < 0.01, "{level} at {hertz} Hz");
    }
}

#[test]
fn is_as_loud_on_average_above_as_below_zero() {
    let settings = json!({ "shape": "tube", "driveDb": 24 });
    let audio = play_through(&distortion(&settings), sine(100.0));
    let second = audio[SONG / 4..SONG * 3 / 4].iter();
    let average = second.map(|frame| frame[0]).sum::<f64>() / 48_000.0;
    assert!(average.abs() < 1e-3, "{average}");
}

#[test]
fn keeps_the_speakers_apart_and_gets_completely_silent() {
    let audio = play_through(&distortion(&json!({ "shape": "tube" })), vec![[0.0, 1.0]]);
    assert!(audio.iter().all(|frame| frame[0] == 0.0));
    assert!(peak(&audio) > 0.1);
    assert!(is_silent(&audio[SONG - 1..]));
}

#[test]
fn rings_out_after_the_song() {
    assert_rings_out(&json!({ "name": "distortion", "settings": { "highCutHz": 200 } }));
}
