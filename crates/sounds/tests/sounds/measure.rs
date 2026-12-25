//! Measuring sound.

use std::{
    f64::consts::{PI, TAU},
    iter,
    ops::Range,
};

use moonliner_engine::Frame;
use serde_json::{Value, json};

use crate::studio::{SONG, late_click, play_through, sine};

/// Samples that a spectrum is measured from.
pub const WINDOW: usize = 8192;

/// A level in decibels, where 0 dB is full level.
pub fn db(level: f64) -> f64 {
    20.0 * libm::log10(level.abs())
}

/// The highest level that either speaker reaches.
pub fn peak(audio: &[Frame]) -> f64 {
    let samples = audio.iter().flatten();
    samples.fold(0.0, |peak, sample| sample.abs().max(peak))
}

/// The average power of both speakers.
pub fn power(audio: &[Frame]) -> f64 {
    let squares = audio.iter().flatten().map(|sample| sample * sample);
    squares.sum::<f64>() / real(2 * audio.len())
}

/// How far the peak is above the average level in decibels, which is known as the crest factor.
/// The sound is measured until it is 40 dB quieter than at its loudest.
pub fn crest(audio: &[Frame]) -> f64 {
    let heard = &audio[..samples(decay(audio, 40.0))];
    db(peak(heard) / power(heard).sqrt())
}

/// How many milliseconds it takes until the sound stays this many decibels below its loudest
/// moment. The level is the average over 5 ms.
pub fn decay(audio: &[Frame], quieter: f64) -> f64 {
    let levels: Vec<_> = audio.chunks(240).map(power).collect();
    let loudest = levels.iter().copied().fold(0.0, f64::max);
    let is_loud = |level: &f64| db((level / loudest).sqrt()) > -quieter;
    let last = levels.iter().rposition(is_loud).unwrap_or(0);
    real(last + 1) * 5.0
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

/// How loud the difference between the speakers is, compared to what they play, in decibels.
pub fn sides(audio: &[Frame]) -> f64 {
    let differences = audio.iter().map(|[left, right]| [left - right; 2]);
    db((power(&differences.collect::<Vec<_>>()) / power(audio)).sqrt())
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

/// How loud a tone at any frequency is on each side. It has to be a few hertz away from all
/// others if the audio lasts a second.
pub fn tone(audio: &[Frame], hertz: f64) -> Frame {
    amount(audio, hertz).map(|sum| 2.0 * sum / real(audio.len()))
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

/// The pitch that goes up and down this many times in a window. If the number is odd, each
/// tone that doesn't belong to the note is at a frequency that none of its harmonics has.
pub fn whole_turns(turns: usize) -> f64 {
    real(turns) * 48_000.0 / real(WINDOW)
}

/// The levels of all frequencies on the left in the window from `start` onwards. The one at
/// `n` goes up and down `n` times in the window.
///
/// This is only exact for tones that do so a whole number of times.
pub fn spectrum(audio: &[Frame], start: usize) -> Vec<f64> {
    let values = transform(&audio[start..start + WINDOW]);
    let half = values.into_iter().take(WINDOW / 2);
    half.map(|[real_part, imaginary]| libm::hypot(real_part, imaginary) * 2.0 / real(WINDOW))
        .collect()
}

/// Every frequency in hertz with its power, on the left, in audio of any length.
pub fn powers(audio: &[Frame]) -> Vec<(f64, f64)> {
    let values = transform(audio);
    let hertz = 48_000.0 / real(values.len());
    let half = values.iter().take(values.len() / 2).enumerate();
    half.map(|(i, [real_part, imaginary])| {
        let power = real_part * real_part + imaginary * imaginary;
        (real(i) * hertz, power)
    })
    .collect()
}

/// The part of the power that lies between two frequencies in hertz, from 0 to 1.
pub fn share(audio: &[Frame], hertz: Range<f64>) -> f64 {
    let powers = powers(audio);
    let all: f64 = powers.iter().map(|(_, power)| power).sum();
    let inside = powers.iter().filter(|(at, _)| hertz.contains(at));
    inside.map(|(_, power)| power).sum::<f64>() / all
}

/// The loudest frequency in hertz between two others.
pub fn loudest(audio: &[Frame], hertz: Range<f64>) -> f64 {
    let inside = powers(audio)
        .into_iter()
        .filter(|(at, _)| hertz.contains(at));
    inside
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .map_or(0.0, |(at, _)| at)
}

/// The power of a sound on the left between two frequencies in hertz, for each hertz.
pub fn density(audio: &[Frame], from: f64, to: f64) -> f64 {
    let window = |start| {
        let levels = (0_u32..).zip(spectrum(audio, start));
        let hertz = levels.map(|(i, level)| (f64::from(i) * whole_turns(1), level));
        let band = hertz.filter(|(hertz, _)| (from..to).contains(hertz));
        band.map(|(_, level)| level * level).sum::<f64>()
    };
    let starts = (0..=audio.len() - WINDOW).step_by(WINDOW);
    let windows = starts.clone().count();
    starts.map(window).sum::<f64>() / real(windows) / (to - from)
}

/// How many cents the tone on the left is higher than one that goes up and down `turns` times
/// in a window. It has to be within half a turn of it.
pub fn cents(audio: &[Frame], start: usize, turns: usize) -> f64 {
    let angle = |start| {
        let [real, imaginary] = transform(&audio[start..start + WINDOW])[turns];
        libm::atan2(imaginary, real)
    };
    let ahead = libm::remainder(angle(start + WINDOW) - angle(start), TAU) / TAU;
    1200.0 * libm::log2(1.0 + ahead / real(turns))
}

/// The pitch in hertz of a plain tone at a time in milliseconds, from the two moments around it
/// at which the wave starts to rise above 0.
pub fn pitch_at(audio: &[Frame], ms: f64) -> f64 {
    let rises: Vec<f64> = (1..audio.len())
        .filter(|&i| audio[i - 1][0] < 0.0 && audio[i][0] >= 0.0)
        .map(|i| {
            let (before, after) = (audio[i - 1][0], audio[i][0]);
            real(i - 1) + before / (before - after)
        })
        .collect();
    let next = rises.partition_point(|rise| *rise < ms * 48.0);
    48_000.0 / (rises[next] - rises[next - 1])
}

/// How loud the loudest tone is that anybody could hear and that isn't a harmonic of the note,
/// in decibels below its loudest harmonic. The note goes up and down `turns` times in the
/// window.
pub fn impurity(audio: &[Frame], start: usize, turns: usize) -> f64 {
    let (mut harmonics, mut others) = (0.0_f64, 0.0_f64);
    for (i, level) in spectrum(audio, start).into_iter().enumerate().skip(1) {
        if i % turns == 0 {
            harmonics = harmonics.max(level);
        } else if whole_turns(i) < 20_000.0 {
            others = others.max(level);
        }
    }
    db(others / harmonics)
}

/// Whether one of these harmonics, which come with their frequencies, is louder than both of its
/// neighbours and less than their distance away from a frequency.
pub fn has_peak(harmonics: &[(f64, f64)], hertz: f64) -> bool {
    harmonics.windows(3).any(|around| {
        let [(below, left), (at, level), (_, right)] = [around[0], around[1], around[2]];
        (at - hertz).abs() < at - below && level > left.max(right)
    })
}

/// The same audio, but fading in and out by the window of Blackman and Harris. Tones that ring all
/// the time then stay within a few steps of the spectrum.
pub fn windowed(audio: &[Frame]) -> Vec<Frame> {
    let frames = audio.iter().enumerate();
    let faded = frames.map(|(i, frame)| {
        let wave = |times: f64| libm::cos(TAU * times * real(i) / real(audio.len()));
        let window = 0.35875 - 0.48829 * wave(1.0) + 0.14128 * wave(2.0) - 0.01168 * wave(3.0);
        frame.map(|sample| sample * window)
    });
    faded.collect()
}

/// The Fourier transform of the left speaker, by the method of Cooley and Tukey. Silence is added
/// until there is a power of two of samples.
fn transform(audio: &[Frame]) -> Vec<[f64; 2]> {
    let mut values: Vec<_> = audio.iter().map(|frame| [frame[0], 0.0]).collect();
    let size = values.len().next_power_of_two();
    values.resize(size, [0.0; 2]);
    for i in 1..size {
        let mirrored = i.reverse_bits() >> (size.leading_zeros() + 1);
        if i < mirrored {
            values.swap(i, mirrored);
        }
    }
    let turns: Vec<_> = (0..size / 2)
        .map(|i| libm::sincos(-TAU * real(i) / real(size)))
        .collect();
    let mut half = 1;
    while half < size {
        let turns = turns.iter().step_by(size / (2 * half));
        for part in values.chunks_exact_mut(2 * half) {
            let (first, second) = part.split_at_mut(half);
            for ((a, b), (sin, cos)) in first.iter_mut().zip(second).zip(turns.clone()) {
                let turned = [b[0] * cos - b[1] * sin, b[0] * sin + b[1] * cos];
                *b = [a[0] - turned[0], a[1] - turned[1]];
                *a = [a[0] + turned[0], a[1] + turned[1]];
            }
        }
        half *= 2;
    }
    values
}

/// The samples in some milliseconds.
pub fn samples(ms: f64) -> usize {
    usize::try_from(moonliner_engine::samples(ms / 1000.0)).expect("time doesn't go back")
}

/// A few evenly spaced numbers.
pub fn steps(from: f64, to: f64, count: usize) -> impl Iterator<Item = f64> {
    let step = (to - from) / real(count - 1);
    iter::successors(Some(from), move |value| Some(value + step)).take(count)
}

/// A number of samples or of anything else that is counted.
#[expect(clippy::cast_precision_loss, reason = "it is small")]
pub fn real(number: usize) -> f64 {
    number as f64
}

#[track_caller]
pub fn assert_near(actual: f64, expected: f64, margin: f64) {
    assert!(
        (actual - expected).abs() < margin,
        "expected {expected}, got {actual}"
    );
}

#[track_caller]
pub fn assert_within(value: f64, range: Range<f64>) {
    assert!(range.contains(&value), "{value} is not in {range:?}");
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
