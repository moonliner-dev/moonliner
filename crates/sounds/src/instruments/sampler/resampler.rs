//! Reading a recording between two samples, and faster than it was recorded.

use std::sync::OnceLock;

use moonliner_engine::Frame;

use crate::dsp::{whole, windowed_sinc};

/// How many samples count on each side of the place that is read.
const SIDE: u16 = 24;

/// How many weights are worked out in advance from one sample to the next. Those in between are
/// taken from a straight line, and what is wrong with that is 116 dB below the sound.
const STEPS: u16 = 512;

/// How round the ends of the filter are, which is 0.1102 (96 - 8.7).
const BETA: f64 = 9.62;

/// Finds the sound between samples with a sinc, which is what an ideal filter does.
///
/// A recording that is played faster gets higher, and what gets above half the sample rate would
/// come back as other tones, which is known as aliasing. The filter then gets lower by as much, and
/// takes that away first. It lets everything through that ends up below 20 kHz, and takes 96 dB off
/// what would end up above 28 kHz. What is in between can only come back above 20 kHz, where nobody
/// hears it.
///
/// One that is played slower keeps everything up to 20 kHz in the recording. What it has between
/// 20 and 24 kHz also comes back, mirrored at 24 kHz, and moves down with the rest: an octave
/// lower, that is between 10 and 14 kHz. Most recordings have hardly anything there.
///
/// The method is from J. O. Smith, [*Digital Audio
/// Resampling*](https://ccrma.stanford.edu/~jos/resample/), and the window is Kaiser's.
pub(super) struct Resampler {
    /// How much a sample counts by its distance, and how much further on the next weight is.
    weights: Vec<[f64; 2]>,
}

impl Resampler {
    pub(super) fn shared() -> &'static Self {
        static SHARED: OnceLock<Resampler> = OnceLock::new();
        SHARED.get_or_init(Self::new)
    }

    fn new() -> Self {
        // The furthest sample can be almost one place too far away, and then doesn't count.
        let places = 0..(SIDE + 1) * STEPS;
        let weights = places.map(|place| {
            let [this, next] = [place, place + 1].map(|at| {
                let distance = f64::from(at) / f64::from(STEPS);
                windowed_sinc(distance, SIDE.into(), BETA)
            });
            [this, next - this]
        });
        Self {
            weights: weights.collect(),
        }
    }

    /// How many frames it needs to see on each side of a place at some speed.
    pub(super) fn reach(speed: f64) -> usize {
        whole((stretch(speed) * f64::from(SIDE)).ceil())
    }

    /// The sound at a place that is this many samples after the first of some frames. `speed`
    /// says how many samples further the next place is.
    ///
    /// The frames have to be all that are in reach. Any that are left out are silent.
    pub(super) fn read(
        &self,
        frames: impl Iterator<Item = Frame>,
        place: f64,
        speed: f64,
    ) -> Frame {
        let stretch = stretch(speed);
        let steps = f64::from(STEPS) / stretch;
        let mut sum = [0.0; 2];
        let mut distance = place;
        for [left, right] in frames {
            let step = distance.abs() * steps;
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "it is the place of a weight"
            )]
            let before = step as u32;
            let [weight, further] = self.weights[before as usize];
            let weight = weight + further * (step - f64::from(before));
            sum[0] += left * weight;
            sum[1] += right * weight;
            distance -= 1.0;
        }
        sum.map(|sample| sample / stretch)
    }
}

/// How much wider the filter is than one for a recording that is played as it is.
fn stretch(speed: f64) -> f64 {
    speed.max(1.0)
}
