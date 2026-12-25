//! The fall of the pitch when a drum is hit.

use super::Fall;
use crate::dsp::ratio;

/// A pitch that starts higher and falls to where it stays.
pub(super) struct Dive {
    /// How far above its last pitch the drum starts, where 1 is as far as that is above 0.
    height: f64,
    fall: Fall,
}

impl Dive {
    /// Falls by some semitones in some seconds, along a curve as that of [`Fall`].
    pub(super) fn new(semitones: f64, seconds: f64, curve: f64) -> Self {
        Self {
            height: ratio(semitones) - 1.0,
            fall: Fall::new(seconds, curve),
        }
    }

    /// How many times higher the pitch is in the next sample at the higher rate than at the end.
    pub(super) fn next(&mut self) -> f64 {
        1.0 + self.height * self.fall.next()
    }
}
