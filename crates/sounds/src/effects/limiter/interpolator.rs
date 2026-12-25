//! Finding the level that a sound reaches between its samples.

use std::array;

use moonliner_engine::Frame;

use crate::dsp::windowed_sinc;

/// How many points there are for each sample, which is what Annex 2 of
/// [ITU-R BS.1770-5](https://www.itu.int/rec/R-REC-BS.1770-5-202311-I) asks for.
const POINTS: usize = 4;

/// How many samples count on each side of a point.
const SIDE: u8 = 24;
const SAMPLES: usize = 2 * SIDE as usize;

/// How round the ends of the window are. Kaiser's formula gives this for a filter that is right
/// to within 50 dB, which this one is up to 22 kHz.
const BETA: f64 = 4.53;

/// Finds points on the curve that a speaker makes of the samples.
pub(super) struct Interpolator {
    /// How much each of the last samples counts, for each point.
    weights: [[f64; SAMPLES]; POINTS],
    /// The last frames, from old to new.
    recent: [Frame; SAMPLES],
}

impl Interpolator {
    /// How many samples later a frame comes out.
    pub(super) const LATENCY: u8 = SIDE;

    pub(super) fn new() -> Self {
        let weights = array::from_fn(|point| {
            array::from_fn(|sample| {
                #[expect(clippy::cast_precision_loss, reason = "they are small")]
                let (point, sample) = (point as f64 / POINTS as f64, sample as f64);
                let distance = sample - (f64::from(SIDE) - 1.0) - point;
                windowed_sinc(distance, SIDE.into(), BETA)
            })
        });
        Self {
            weights,
            recent: [[0.0; 2]; SAMPLES],
        }
    }

    /// Takes in the next frame. Returns an earlier one, and the points between it and the one
    /// after it.
    pub(super) fn process(&mut self, frame: Frame) -> [Frame; POINTS] {
        self.recent.rotate_left(1);
        self.recent[SAMPLES - 1] = frame;
        self.weights.map(|weights| {
            let mut sum = [0.0; 2];
            for (frame, weight) in self.recent.iter().zip(weights) {
                sum[0] += frame[0] * weight;
                sum[1] += frame[1] * weight;
            }
            sum
        })
    }
}
