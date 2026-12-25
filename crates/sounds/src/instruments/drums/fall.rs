//! Falling, as the level and the pitch of a drum do.

use crate::dsp::{EnvelopeCurve, FAST_RATE};

/// Falls from 1 to 0, and stays there.
#[derive(Clone)]
pub(super) struct Fall {
    /// How many samples have gone by at the higher rate.
    now: f64,
    /// How many it takes.
    length: f64,
    curve: EnvelopeCurve,
}

impl Fall {
    /// At a curve of 1, it falls by the same ratio in the same time, as a drum that rings does.
    /// At 0 the way is straight, and at -1 it first stays up and then falls ever faster.
    pub(super) fn new(seconds: f64, curve: f64) -> Self {
        Self {
            now: 0.0,
            length: seconds * FAST_RATE,
            curve: EnvelopeCurve::new(curve),
        }
    }

    /// The value for the next sample at the higher rate.
    pub(super) fn next(&mut self) -> f64 {
        let way = self.now / self.length;
        self.now += 1.0;
        if way >= 1.0 {
            return 0.0;
        }
        1.0 - self.curve.at(way)
    }
}
