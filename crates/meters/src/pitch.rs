//! How sharp or flat a track is.
//!
//! The notes are known, so there is no need to search for the pitch. The sound is
//! compared with a steady tone at the written frequency of each overtone. If it is sharp
//! or flat, it runs ahead of that tone or falls behind, and the speed at which it does so
//! is the error. This is the pulse-pair method of radar engineering, as described by
//! [Zrnić (1977)](https://data-ww3.ifremer.fr/BIB/Zrnic_1977.pdf). How steadily the sound
//! runs ahead tells a tone from noise.

use std::{
    f64::consts::{SQRT_2, TAU},
    ops::Range,
};

use crate::{
    SAMPLE_RATE,
    complex::{Complex, add, conjugate, multiply, power},
    statistics::{Deviation, average, number, whole},
};

/// The frequencies that people hear, in hertz.
const HEARD: Range<f64> = 20.0..20_000.0;

/// Overtones that are measured, counting the note itself as the first.
const OVERTONES: u8 = 5;

/// Seconds at the start of a note that don't count, while it finds its pitch.
const ATTACK: f64 = 0.05;

/// Waves in the window that picks out one overtone. Other sounds are shut out if they
/// are more than a tenth higher or lower, which is a little less than two semitones.
const WINDOW: f64 = 20.0;

/// Waves from one window to the next.
const STEP: f64 = 5.0;

/// The fewest windows that show whether an overtone is steady.
const FEWEST: usize = 3;

/// How steady an overtone must be, from 0 for noise to 1 for a tone that never changes.
const STEADY: f64 = 0.8;

/// The smallest share of the power of the track that an overtone must have.
const AUDIBLE: f64 = 0.01;

/// How often each note is measured, each time closer to its real pitch.
const PASSES: u8 = 3;

/// One in this many notes has to be measured.
const ENOUGH: usize = 3;

/// The largest spread in cents. Notes that differ by more have no pitch in common.
const AGREEING: f64 = 30.0;

/// A note as it was written.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Note {
    /// When the note starts, in seconds from the start of the audio.
    pub start: f64,
    /// When the note is let go, in seconds from the start of the audio.
    pub end: f64,
    /// The pitch of the note, in hertz.
    pub frequency: f64,
}

/// Measures how sharp a track is, in cents, which are hundredths of a semitone. A
/// negative error is flat.
///
/// Errors of up to a semitone can be measured. The result is within 1 cent for steady
/// tones. With vibrato of up to 50 cents to each side it is the pitch in the middle, to
/// within a few cents.
/// An instrument that plays in the wrong octave looks as if it were in tune, because the
/// two share their overtones.
///
/// Notes in a chord are measured by the overtones that no other note comes near. That
/// leaves nothing to measure for notes a semitone apart, or for the upper note of an
/// octave. Very short notes can't be measured either: a note needs about 0.05 seconds,
/// and then 30 waves of one of its first five overtones.
///
/// The result is `None` if less than a third of the notes can be measured, or if they
/// don't agree, as with drums and many bells.
#[must_use]
pub fn pitch_error(audio: &[[f32; 2]], notes: &[Note]) -> Option<Deviation> {
    let errors = notes.iter().enumerate().filter_map(|(i, note)| {
        let others = notes[..i].iter().chain(&notes[i + 1..]);
        let ringing: Vec<f64> = others
            .filter(|other| other.start < note.end && other.end > note.start + ATTACK)
            .map(|other| other.frequency)
            .collect();
        let sound = audio.get(sample_at(note.start + ATTACK)..sample_at(note.end))?;
        note_error(sound, note.frequency, &ringing)
    });
    Deviation::of(errors.collect())
        .filter(|error| error.notes * ENOUGH >= notes.len() && error.spread <= AGREEING)
}

/// The error of one note in cents.
fn note_error(sound: &[[f32; 2]], frequency: f64, ringing: &[f64]) -> Option<f64> {
    let powers: Vec<f64> = sound
        .iter()
        .map(|frame| power(frame.map(f64::from)))
        .collect();
    let audible = AUDIBLE * average(&powers)?;
    let free: Vec<f64> = (1..=OVERTONES)
        .map(|overtone| f64::from(overtone) * frequency)
        .filter(|&hertz| !ringing.iter().any(|&other| is_near(hertz, other)))
        .collect();

    // A window hears best in its middle, so vibrato seems closer to the middle than it
    // is. Moving the windows to where the sound was found makes up for that.
    let mut error = 0.0;
    for _ in 0..PASSES {
        let shift = libm::exp2(error / 1200.0);
        let (mut sum, mut weight) = (0.0, 0.0);
        for hertz in &free {
            let Some(overtone) = Overtone::measure(sound, hertz * shift) else {
                continue;
            };
            if overtone.steadiness >= STEADY && overtone.power >= audible {
                sum += overtone.cents * overtone.power;
                weight += overtone.power;
            }
        }
        if weight == 0.0 {
            return None;
        }
        error += sum / weight;
    }
    Some(error)
}

/// Whether another note has an overtone that would get into the window of this one.
fn is_near(hertz: f64, other: f64) -> bool {
    let nearest = libm::round(hertz / other).max(1.0) * other;
    (nearest - hertz).abs() < hertz * 2.0 / WINDOW
}

/// What was found near one frequency.
struct Overtone {
    /// How far the sound is from that frequency, in cents.
    cents: f64,
    /// The average power, with both speakers added together.
    power: f64,
    /// From 0 to 1, how evenly the sound runs ahead of that frequency or falls behind.
    steadiness: f64,
}

impl Overtone {
    fn measure(sound: &[[f32; 2]], hertz: f64) -> Option<Self> {
        if !HEARD.contains(&hertz) {
            return None;
        }
        let wave = f64::from(SAMPLE_RATE) / hertz;
        let step = libm::round(wave * STEP);
        let tone = steady_tone(hertz, libm::round(wave * WINDOW));
        let windows: Vec<[Complex; 2]> = sound
            .windows(tone.len())
            .step_by(whole(step))
            .map(|window| compare(window, &tone))
            .collect();
        if windows.len() < FEWEST {
            return None;
        }

        // From one window to the next, a sound that is in tune turns as far as the
        // steady tone does. Anything beyond that is the error.
        let mut turn = [0.0; 2];
        let mut most = 0.0;
        for pair in windows.windows(2) {
            for (now, next) in pair[0].into_iter().zip(pair[1]) {
                turn = add(turn, multiply(next, conjugate(now)));
                most += f64::midpoint(power(now), power(next));
            }
        }
        let expected = TAU * step / wave;
        let [re, im] = multiply(turn, [libm::cos(expected), -libm::sin(expected)]);
        let ahead = libm::atan2(im, re) / expected;

        let powers: Vec<f64> = windows.iter().flatten().copied().map(power).collect();
        Some(Self {
            cents: 1200.0 * libm::log2(1.0 + ahead),
            power: 2.0 * average(&powers)?,
            steadiness: power(turn).sqrt() / most,
        })
    }
}

/// A tone that fades in and out over some samples. Its level is chosen so that
/// [`compare`] gives the average power of a sound at the same frequency.
fn steady_tone(hertz: f64, samples: f64) -> Vec<Complex> {
    (0..whole(samples))
        .map(|i| {
            let fade = 1.0 - libm::cos(TAU * number(i) / samples);
            let level = fade * SQRT_2 / samples;
            let angle = TAU * hertz * number(i) / f64::from(SAMPLE_RATE);
            [level * libm::cos(angle), -level * libm::sin(angle)]
        })
        .collect()
}

/// How much of a tone there is in each speaker, and where it is in its wave.
fn compare(window: &[[f32; 2]], tone: &[Complex]) -> [Complex; 2] {
    let mut sums = [[0.0; 2]; 2];
    for (frame, &tone) in window.iter().zip(tone) {
        for (sum, &sample) in sums.iter_mut().zip(frame) {
            *sum = add(*sum, tone.map(|part| part * f64::from(sample)));
        }
    }
    sums
}

/// The sample at a time. A time before the audio becomes its first sample.
fn sample_at(seconds: f64) -> usize {
    whole(libm::round(seconds * f64::from(SAMPLE_RATE)))
}
