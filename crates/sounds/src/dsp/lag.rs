//! Taking a moment to get somewhere.

use moonliner_engine::SAMPLE_RATE;

use super::{Memo, or_silence};

/// A value that takes its time to get where it is told to go, such as the attack and the release of
/// a compressor. This is known as exponential smoothing.
#[derive(Clone)]
pub(crate) struct Lag {
    value: f64,
    /// The part of the way that is left after one sample.
    left: Memo<f64, f64>,
}

impl Lag {
    /// Starts at a value.
    pub(crate) fn at(value: f64) -> Self {
        Self {
            value,
            left: Memo::new(),
        }
    }

    /// Goes on for one sample. 63 % of the way takes the given time, which is what the time
    /// of an attack or a release usually means.
    pub(crate) fn towards(&mut self, target: f64, seconds: f64) -> f64 {
        let left = self.left.get(seconds, |seconds| {
            libm::exp(-1.0 / (seconds * f64::from(SAMPLE_RATE)))
        });
        self.value = or_silence(target + left * (self.value - target));
        self.value
    }

    /// The same, but it only takes its time on the way down.
    pub(crate) fn down_towards(&mut self, target: f64, seconds: f64) -> f64 {
        self.value = self.value.max(target);
        self.towards(target, seconds)
    }
}
