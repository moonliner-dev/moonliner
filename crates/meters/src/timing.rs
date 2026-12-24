//! How early or late a track is.
//!
//! The start of a note is the moment when it rises fastest in decibels. That is when it
//! first stands out from what was there before, and not when it gets loud, which strings
//! may only do half a second later. The idea is from [Klapuri
//! (1999)](https://researchportal.tuni.fi/en/publications/sound-onset-detection-by-applying-psychoacoustic-knowledge/).
//!
//! The rise is added up over all frequencies, so a note stands out even while others
//! ring. Vibrato is kept from looking like new notes as in [Böck and Widmer
//! (2013)](https://dafx.de/paper-archive/details/0oee-99Z88WL7pSo749gcA).

use std::{collections::VecDeque, ops::Range};

use crate::{
    SAMPLE_RATE,
    spectrum::Spectrum,
    statistics::{Deviation, average, number, whole},
};

/// Samples in the window that is split into frequencies, about 43 milliseconds.
const WINDOW: u16 = 2048;

/// Samples from one window to the next, which is 4 milliseconds.
const STEP: u16 = 192;

/// Each window is compared with the one this many steps earlier.
const GAP: usize = 5;

/// How far below the loudest moment a sound starts to count, as a ratio of power. This
/// is -50 dB.
const FLOOR: f64 = 1e-5;

/// Steps from the start of a sound to the window with its fastest rise, as measured with
/// tones that start at once.
const DELAY: f64 = 1120.0 / 192.0;

/// The largest error that is looked for, in steps. This is 0.3 seconds.
const LARGEST: i32 = 75;

/// An error fits as well as the best one if the notes stand out by at least this share as
/// much. The smallest of those errors is the likeliest.
const AS_GOOD: f64 = 0.9;

/// How far a note may be from the others, in steps. This is 40 milliseconds.
const LOOSE: i32 = 10;

/// How clearly the notes must stand out from the rest of the track, in standard errors.
const CLEAR: f64 = 5.0;

/// Measures how late a track is, in milliseconds. A negative error is early.
///
/// `starts` holds the time in seconds at which each note was written. This works for
/// drums as well as for pitched instruments.
///
/// Errors of up to 300 milliseconds can be measured, to within 5 milliseconds for sounds
/// that start at once. If all notes are evenly spaced, a track that is late by more than
/// half of that space looks the same as one that is early, and the smaller error is
/// reported.
///
/// A sound that swells in seems late by up to a fifth of the time that it takes to reach
/// full level. Recordings of soft strings can be almost silent at first, and then they
/// seem later still, by as much as 0.2 seconds. To tell a slow instrument from a late
/// track, compare the result with that of the same instrument playing on time.
///
/// The result is `None` if the notes don't stand out at one steady distance from where
/// they were written, such as in silence, in a sound that never changes, or in a track
/// that plays something else.
#[must_use]
pub fn timing_error(audio: &[[f32; 2]], starts: &[f64]) -> Option<Deviation> {
    let mut starts = starts.to_vec();
    starts.sort_by(f64::total_cmp);
    starts.dedup();

    let rises = rises(audio);
    let smooth = smoothed(&rises);
    let together = |late| {
        let values: Vec<f64> = starts
            .iter()
            .map(|&start| near(&smooth, start, late).1)
            .collect();
        average(&values)
    };
    let heights: Vec<(i32, f64)> = (-LARGEST..=LARGEST)
        .filter_map(|late| Some((late, together(late)?)))
        .collect();
    let highest = heights
        .iter()
        .map(|&(_, height)| height)
        .fold(0.0, f64::max);
    // Evenly spaced notes also match when each is taken for the one before or after it.
    let (late, height) = heights
        .into_iter()
        .filter(|&(_, height)| height >= highest * AS_GOOD)
        .min_by_key(|(late, _)| late.abs())?;

    // Times that have nothing to do with the track also fall on some of its rises.
    let usual = average(&smooth)?;
    let squares: Vec<f64> = smooth.iter().map(|x| (x - usual) * (x - usual)).collect();
    let by_chance = (average(&squares)? / number(starts.len())).sqrt();
    if height - usual <= CLEAR * by_chance {
        return None;
    }

    let errors = starts.iter().filter_map(|&start| {
        (late - LOOSE..=late + LOOSE)
            .map(|late| near(&rises, start, late))
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(error, _)| error)
    });
    Deviation::of(errors.collect())
}

/// How fast the sound rises at each step, added up over all frequencies.
fn rises(audio: &[[f32; 2]]) -> Vec<f64> {
    let spectrum = Spectrum::new(WINDOW);
    let window = usize::from(WINDOW);
    let mut after_silence = vec![[0.0; 2]; window];
    after_silence.extend(audio);

    let bands = bands(window / 2);
    let powers = |window| {
        let powers = spectrum.powers(window);
        let sums = bands.iter().map(|band| powers[band.clone()].iter().sum());
        sums.collect::<Vec<f64>>()
    };
    let loudest = after_silence
        .chunks_exact(window)
        .map(|window| powers(window).iter().sum())
        .fold(f64::MIN_POSITIVE, f64::max);

    let mut before = VecDeque::from(vec![vec![0.0; bands.len()]; GAP]);
    after_silence
        .windows(window)
        .step_by(usize::from(STEP))
        .map(|window| {
            let levels: Vec<f64> = powers(window)
                .into_iter()
                .map(|power| libm::log1p(power / (loudest * FLOOR)))
                .collect();
            let rise = before.pop_front().map_or(0.0, |before| {
                let rises = levels.iter().zip(before).map(|(now, then)| now - then);
                rises.map(|rise| rise.max(0.0)).sum()
            });
            // Vibrato moves a tone to the band next to it and back.
            let highest_near = |i: usize| {
                let bands = &levels[i.saturating_sub(1)..levels.len().min(i + 2)];
                bands.iter().copied().fold(0.0, f64::max)
            };
            before.push_back((0..levels.len()).map(highest_near).collect());
            rise
        })
        .collect()
}

/// Ranges of neighbouring frequencies, each a quarter tone wide or a single frequency.
fn bands(end: usize) -> Vec<Range<usize>> {
    let quarter_tone = |i| whole(24.0 * libm::log2(number(i)));
    let frequencies: Vec<usize> = (1..end).collect();
    frequencies
        .chunk_by(|&a, &b| quarter_tone(a) == quarter_tone(b))
        .map(|band| band[0]..band[0] + band.len())
        .collect()
}

/// A curve without its finest detail, so that notes a few milliseconds apart add up.
fn smoothed(curve: &[f64]) -> Vec<f64> {
    let once = |curve: &[f64]| -> Vec<f64> {
        let neighbours = |i: usize| &curve[i.saturating_sub(1)..curve.len().min(i + 2)];
        let sums = (0..curve.len()).map(|i| neighbours(i).iter().sum());
        sums.collect()
    };
    once(&once(curve))
}

/// The value of a curve some steps later than a note was written, and the error in
/// milliseconds that this place stands for.
fn near(curve: &[f64], start: f64, late: i32) -> (f64, f64) {
    let steps_in_second = f64::from(SAMPLE_RATE) / f64::from(STEP);
    let step = libm::round(start * steps_in_second + DELAY) + f64::from(late);
    let error = (step - DELAY) / steps_in_second - start;
    // A time before the audio becomes step 0, which is always silent.
    let value = curve.get(whole(step)).copied().unwrap_or(0.0);
    (error * 1000.0, value)
}
