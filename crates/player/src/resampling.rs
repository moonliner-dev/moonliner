//! Bringing a recording to the sample rate of the engine.

use std::iter;

use moonliner_engine::{Recording, SAMPLE_RATE};
use moonliner_sounds::windowed_sinc;

use crate::wav::rounded;

/// How many samples count on each side of a place, at the lower of the two rates.
///
/// By Kaiser's formula, this lets everything through up to 92% of what the lower rate can hold,
/// which is 20.3 kHz for a CD.
const SIDE: f64 = 40.0;

/// How round the ends of the filter are, which is 0.1102 (96 - 8.7). What can't be heard at the
/// lower rate would come back as other tones, and is made 96 dB quieter.
const BETA: f64 = 9.62;

/// Finds the sound between the samples of a recording, at each place where the engine has one.
///
/// The method is from J. O. Smith, [*Digital Audio
/// Resampling*](https://ccrma.stanford.edu/~jos/resample/). The places are counted in whole
/// numbers, so a long recording doesn't drift.
pub(crate) fn resampled(frames: Vec<[f32; 2]>, rate: u32) -> Recording {
    if rate == SAMPLE_RATE {
        return frames.into();
    }
    // A higher rate has more than the engine can hold, so the filter gets lower and longer.
    let stretch = (f64::from(rate) / f64::from(SAMPLE_RATE)).max(1.0);
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "it is a few hundred at most"
    )]
    let reach = (SIDE * stretch).ceil() as u32;

    // Each place is the frame before it, and the rest of the way in parts of the engine's rate.
    let places = iter::successors(Some((0_usize, 0)), |&(frame, rest)| {
        let rest = rest + rate;
        Some((frame + (rest / SAMPLE_RATE) as usize, rest % SAMPLE_RATE))
    });
    // After this many places, they fall between two frames as they did at first.
    let period = SAMPLE_RATE / greatest_common_divisor(rate, SAMPLE_RATE);
    let rests = places.clone().take(period as usize).map(|(_, rest)| rest);
    let weights: Vec<Vec<f64>> = rests
        .map(|rest| {
            let before = f64::from(reach - 1) + f64::from(rest) / f64::from(SAMPLE_RATE);
            let distances = (0..2 * reach).map(|i| f64::from(i) - before);
            distances
                .map(|distance| windowed_sinc(distance / stretch, SIDE, BETA) / stretch)
                .collect()
        })
        .collect();

    let places = places.take_while(|&(frame, _)| frame < frames.len());
    let samples = places
        .zip(weights.iter().cycle())
        .map(|((frame, _), weights)| {
            // The first weights are for frames before the recording.
            let missing = (reach as usize).saturating_sub(frame + 1);
            let seen = &frames[frame + 1 + missing - reach as usize..];
            let mut sum = [0.0; 2];
            for ([left, right], weight) in seen.iter().zip(&weights[missing..]) {
                sum[0] += f64::from(*left) * weight;
                sum[1] += f64::from(*right) * weight;
            }
            sum.map(rounded)
        });
    samples.collect()
}

fn greatest_common_divisor(a: u32, b: u32) -> u32 {
    if b == 0 {
        a
    } else {
        greatest_common_divisor(b, a % b)
    }
}
