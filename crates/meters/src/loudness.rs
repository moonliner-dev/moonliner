//! How loud a song seems to a listener.
//!
//! The levels follow [ITU-R BS.1770-5](https://www.itu.int/rec/R-REC-BS.1770-5-202311-I)
//! and [EBU Tech 3341](https://tech.ebu.ch/publications/tech3341), and the range follows
//! [EBU Tech 3342](https://tech.ebu.ch/publications/tech3342).

use std::f64::consts::TAU;

use crate::SAMPLE_RATE;

/// Samples in one slice of 10 milliseconds. Every window is made of whole slices.
const SLICE: u16 = 480;

/// Slices in the 0.4 seconds of a momentary level.
const MOMENTARY: u16 = 40;

/// Slices in the 3 seconds of a short-term level.
const SHORT_TERM: u16 = 300;

/// Slices from one window to the next where the standards take 10 levels in a second.
const STEP: usize = 10;

/// Anything quieter than this, in LUFS, counts as silence.
const SILENCE: f64 = -70.0;

/// How loud a piece of audio is.
///
/// Levels are in LUFS, a scale in decibels that follows how the ear weighs low and high
/// sounds. Spotify, for one, plays music at about -14 LUFS.
#[derive(Clone, Debug, PartialEq)]
pub struct Loudness {
    /// The loudness of the whole piece, in LUFS. Silence and very quiet passages don't
    /// count. It is `None` if the audio is shorter than 0.4 seconds or never gets louder
    /// than -70 LUFS.
    pub integrated: Option<f64>,
    /// How far the quiet passages are below the loud ones, in decibels. It is `None` if
    /// the audio is shorter than 3 seconds or never gets louder than -70 LUFS.
    pub range: Option<f64>,
    /// The loudness of every stretch of 0.4 seconds, in LUFS. The first starts with the
    /// audio, and each of the others 10 milliseconds after the one before. Complete
    /// silence is negative infinity.
    pub momentary: Vec<f64>,
    /// The same for every stretch of 3 seconds.
    pub short_term: Vec<f64>,
}

/// Measures how loud a piece of audio is.
#[must_use]
pub fn loudness(audio: &[[f32; 2]]) -> Loudness {
    let slices = weighted_power(audio);
    let momentary = averages(&slices, MOMENTARY);
    let short_term = averages(&slices, SHORT_TERM);
    Loudness {
        integrated: integrated(&momentary),
        range: range(&short_term),
        momentary: momentary.into_iter().map(lufs).collect(),
        short_term: short_term.into_iter().map(lufs).collect(),
    }
}

/// The power of each slice, after filters that copy how the ear weighs low and high
/// sounds. The two speakers are added together.
fn weighted_power(audio: &[[f32; 2]]) -> Vec<f64> {
    let mut energy = Energy::default();
    audio
        .chunks_exact(usize::from(SLICE))
        .map(|slice| energy.next(slice) / f64::from(SLICE))
        .collect()
}

/// Adds up how much there is to hear in a sound that comes piece by piece.
#[derive(Clone, Default)]
pub struct Energy([Weighting; 2]);

impl Energy {
    /// The energy of the next piece, after filters that copy how the ear weighs low and high
    /// sounds. The energies of all pieces of a passage, divided by its samples, are the power
    /// that [`lufs`] turns into its loudness.
    pub fn next(&mut self, piece: &[[f32; 2]]) -> f64 {
        let mut sum = 0.0;
        for frame in piece {
            for (filter, &sample) in self.0.iter_mut().zip(frame) {
                let sample = filter.next(f64::from(sample));
                sum += sample * sample;
            }
        }
        for memory in self
            .0
            .iter_mut()
            .flat_map(|filter| [&mut filter.head, &mut filter.lows])
        {
            memory.settle();
        }
        sum
    }
}

/// The average power of every window of some slices.
fn averages(slices: &[f64], window: u16) -> Vec<f64> {
    slices
        .windows(usize::from(window))
        .map(|window_slices| window_slices.iter().sum::<f64>() / f64::from(window))
        .collect()
}

/// A power as a level in LUFS. Complete silence is negative infinity.
#[must_use]
pub fn lufs(power: f64) -> f64 {
    // The offset makes up for what the filters add at 997 Hz.
    10.0 * libm::log10(power) - 0.691
}

fn integrated(momentary: &[f64]) -> Option<f64> {
    let blocks: Vec<f64> = momentary.iter().copied().step_by(STEP).collect();
    let gate = lufs(average_above(&blocks, SILENCE)?) - 10.0;
    average_above(&blocks, gate.max(SILENCE)).map(lufs)
}

/// The average of the powers whose level is above a gate, if there are any.
fn average_above(powers: &[f64], gate: f64) -> Option<f64> {
    let (sum, count) = powers
        .iter()
        .filter(|&&power| lufs(power) > gate)
        .fold((0.0, 0.0), |(sum, count), power| (sum + power, count + 1.0));
    (count > 0.0).then(|| sum / count)
}

/// The distance between the 10th and the 95th percentile of the short-term levels.
/// Levels more than 20 dB below the average don't count, such as a fade-out.
fn range(short_term: &[f64]) -> Option<f64> {
    let powers: Vec<f64> = short_term.iter().copied().step_by(STEP).collect();
    let gate = lufs(average_above(&powers, SILENCE)?) - 20.0;
    let mut levels: Vec<f64> = powers
        .into_iter()
        .map(lufs)
        .filter(|&level| level > gate.max(SILENCE))
        .collect();
    levels.sort_by(f64::total_cmp);
    let percentile = |percent| levels[((levels.len() - 1) * percent + 50) / 100];
    Some(percentile(95) - percentile(10))
}

/// The two filters of BS.1770. The first lifts high sounds, as a listener's head does.
/// The second takes away the lowest sounds, which the ear hardly notices.
#[derive(Clone, Copy, Default)]
struct Weighting {
    head: Memory,
    lows: Memory,
}

const HEAD: Coefficients = (
    [
        1.535_124_859_586_97,
        -2.691_696_189_406_38,
        1.198_392_810_852_85,
    ],
    [-1.690_659_293_182_41, 0.732_480_774_215_85],
);
const LOWS: Coefficients = (
    [1.0, -2.0, 1.0],
    [-1.990_047_454_833_98, 0.990_072_250_366_21],
);

impl Weighting {
    fn next(&mut self, sample: f64) -> f64 {
        let lifted = self.head.filter(sample, HEAD);
        self.lows.filter(lifted, LOWS)
    }
}

/// How much more or less of its power the ear hears of a frequency in hertz, by the same
/// filters.
pub(crate) fn weight(hertz: f64) -> f64 {
    let angle = TAU * hertz / f64::from(SAMPLE_RATE);
    let power = |[a, b, c]: [f64; 3]| {
        let re = a + b * libm::cos(angle) + c * libm::cos(2.0 * angle);
        let im = b * libm::sin(angle) + c * libm::sin(2.0 * angle);
        re * re + im * im
    };
    let gain = |(b, [a1, a2]): Coefficients| power(b) / power([1.0, a1, a2]);
    gain(HEAD) * gain(LOWS)
}

/// The coefficients of a second-order filter, `b` and `a`, as the standard names them, without
/// `a0`, which is 1.
type Coefficients = ([f64; 3], [f64; 2]);

/// What a second-order filter remembers of the samples before.
#[derive(Clone, Copy, Default)]
struct Memory([f64; 2]);

impl Memory {
    /// Forgets what is far too quiet to matter. In silence the numbers would otherwise get so
    /// small that computers need many times longer for them.
    fn settle(&mut self) {
        if self.0.iter().all(|value| value.abs() < 1e-30) {
            self.0 = [0.0; 2];
        }
    }

    fn filter(&mut self, sample: f64, (b, a): Coefficients) -> f64 {
        let output = b[0] * sample + self.0[0];
        self.0 = [
            b[1] * sample - a[0] * output + self.0[1],
            b[2] * sample - a[1] * output,
        ];
        output
    }
}
