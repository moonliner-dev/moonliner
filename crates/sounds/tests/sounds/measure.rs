//! Measuring sound.

use std::f64::consts::{PI, TAU};

use moonliner_engine::Frame;
use serde_json::{Value, json};

use crate::studio::{SONG, late_click, play_through, sine};

/// A level in decibels, where 0 dB is full level.
pub fn db(level: f64) -> f64 {
    20.0 * libm::log10(level.abs())
}

/// The highest level that either speaker reaches.
pub fn peak(audio: &[Frame]) -> f64 {
    let samples = audio.iter().flatten();
    samples.fold(0.0, |peak, sample| sample.abs().max(peak))
}

/// How sharp the sharpest corner in the sound is. A jump from silence to full level has 1, and a
/// low tone has almost nothing.
pub fn sharpness(audio: &[Frame]) -> f64 {
    let corners = audio.windows(3).flat_map(|frames| {
        [0, 1].map(|side| (frames[0][side] - 2.0 * frames[1][side] + frames[2][side]).abs())
    });
    corners.fold(0.0, f64::max)
}

/// The largest difference between two sounds.
pub fn difference(one: &[Frame], other: &[Frame]) -> f64 {
    let pairs = one.iter().flatten().zip(other.iter().flatten());
    pairs.fold(0.0, |most, (one, other)| (one - other).abs().max(most))
}

pub fn is_silent(audio: &[Frame]) -> bool {
    audio.iter().flatten().all(|sample| *sample == 0.0)
}

/// Where the first sound starts.
pub fn start(audio: &[Frame]) -> usize {
    let quiet = peak(audio) / 100.0;
    let is_loud = |frame: &Frame| peak(&[*frame]) > quiet;
    audio.iter().position(is_loud).expect("there is a sound")
}

/// The place of the last frame that isn't silent.
pub fn last_sound(audio: &[Frame]) -> usize {
    let last = audio.iter().rposition(|frame| !is_silent(&[*frame]));
    last.expect("there is a sound")
}

/// How much of a frequency, in hertz, there is on the left and on the right.
///
/// If the audio is the answer to a click, this is how many times louder a tone becomes.
pub fn amount(audio: &[Frame], hertz: f64) -> Frame {
    let mut sums = [[0.0; 2]; 2];
    for (frame, now) in audio.iter().zip(0_u32..) {
        let (sin, cos) = libm::sincos(TAU * hertz * f64::from(now) / 48_000.0);
        for ([real, imaginary], sample) in sums.iter_mut().zip(frame) {
            *real += sample * cos;
            *imaginary += sample * sin;
        }
    }
    sums.map(|[real, imaginary]| libm::hypot(real, imaginary))
}

/// How many times louder an effect makes a tone at each of these frequencies, in hertz.
pub fn response(effect: &Value, frequencies: &[f64]) -> Vec<f64> {
    let audio = play_through(&json!([effect]), vec![[1.0; 2]]);
    let heard = &audio[..=last_sound(&audio)];
    let level = |hertz: &f64| amount(heard, *hertz)[0];
    frequencies.iter().map(level).collect()
}

/// How many times louder a tone gets just after the middle of a song, when a knob jumps, than
/// it is long before or after. It comes in at a level of 1, and counts as no quieter.
pub fn burst(effect: &Value, hertz: f64) -> f64 {
    let audio = play_through(&json!([effect]), sine(hertz));
    let (before, after) = audio[..SONG].split_at(SONG / 2);
    let settled = |half: &[Frame]| peak(&half[SONG / 4..]);
    peak(after) / settled(before).max(settled(after)).max(1.0)
}

/// How many times louder an analogue filter makes a tone, as the W3C Audio EQ Cookbook gives it.
/// `filter` is the name of one of the effects, and `frequency` is 1 at the cutoff.
pub fn analogue(filter: &str, q: f64, frequency: f64) -> f64 {
    let around = frequency / q;
    let above = frequency * frequency;
    let passed = match filter {
        "lowPass" => 1.0,
        "highPass" => above,
        "bandPass" => around,
        "notch" => (1.0 - above).abs(),
        _ => panic!("there is no {filter}"),
    };
    passed / libm::hypot(1.0 - above, around)
}

/// How many times louder a Butterworth filter makes a tone, which stays as flat as it can. A
/// filter of order 2 falls by 12 dB with each octave, and one of order 4 by 24 dB.
pub fn butterworth(filter: &str, order: f64, frequency: f64) -> f64 {
    let ratio = if filter == "lowPass" {
        frequency
    } else {
        1.0 / frequency
    };
    1.0 / libm::sqrt(1.0 + libm::pow(ratio, 2.0 * order))
}

/// Where a frequency of a digital filter is found on the analogue one. The trapezoidal rule
/// squeezes all frequencies up to infinity into those below half the sample rate.
pub fn unsqueezed(hertz: f64) -> f64 {
    libm::tan(PI * hertz / 48_000.0)
}

#[track_caller]
pub fn assert_near(actual: f64, expected: f64, margin: f64) {
    assert!(
        (actual - expected).abs() < margin,
        "expected {expected}, got {actual}"
    );
}

/// Checks that a click on the last sample of a song goes on after it, isn't cut off, and isn't
/// followed by a long silence.
#[track_caller]
pub fn assert_rings_out(effect: &Value) {
    assert_fades(&play_through(&json!([effect]), late_click())[SONG..]);
}

/// Checks the same of any sound, by what is heard after the song.
#[track_caller]
pub fn assert_fades(ring: &[Frame]) {
    assert!(peak(ring) > 0.0, "doesn't ring");
    // A song ends at -90 dB, and what comes after an effect can turn it up.
    let end = peak(&ring[ring.len() * 19 / 20..]);
    assert!(end < peak(ring) / 1e6, "is cut off");
    let second_half = peak(&ring[ring.len() / 2..]);
    assert!(second_half > peak(ring) / 1e7, "is over long before");
}

/// Checks that nobody misses anything at the end of a song, even if what is left of the effect is
/// turned up by 48 dB.
#[track_caller]
pub fn assert_is_gone(effect: &Value) {
    let louder = json!({ "name": "compressor", "settings": { "ratio": 1, "makeUpDb": 24 } });
    let limiter = json!({ "name": "limiter", "settings": { "gainDb": 24 } });
    let audio = play_through(&json!([effect, louder, limiter]), late_click());
    let end = db(peak(&audio[audio.len() * 19 / 20..]));
    assert!(end < -90.0, "the song ends at {end} dB");
}
