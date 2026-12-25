//! Noise around a frequency.

use std::f64::consts::FRAC_PI_2;

use moonliner_engine::Frame;

use crate::dsp::{FAST_RATE, FilterShape, Random, StateVariable, slower};

/// Noise that is as loud whatever its frequency is and however narrow it is. It hardly ever gets
/// above full level.
#[derive(Clone)]
pub(super) struct Hiss {
    random: Random,
    filter: StateVariable,
}

/// The average level, which is the root of the mean square.
const LEVEL: f64 = 0.3;

impl Hiss {
    pub(super) fn new(random: Random) -> Self {
        Self {
            random,
            filter: StateVariable::new(),
        }
    }

    /// The next frame at the higher rate. `q` says how narrow the noise is. Both speakers get
    /// the same if the width is 0, and at 1 they have nothing in common.
    pub(super) fn next(&mut self, hertz: f64, q: f64, width: f64) -> Frame {
        let middle = self.random.next();
        let sides = [0, 1].map(|_| self.random.next());
        // The power of white noise is a third, and is spread over all frequencies up to half the
        // rate. The filter lets as much of it through as if it had steep edges this far apart.
        let share = FRAC_PI_2 * hertz / q / (FAST_RATE / 2.0);
        let level = LEVEL / (share / 3.0 * (width * width + (1.0 - width) * (1.0 - width))).sqrt();
        let noise = sides.map(|side| level * (middle * (1.0 - width) + side * width));
        self.filter
            .process(noise, FilterShape::BandPass, slower(hertz), q)
    }
}
