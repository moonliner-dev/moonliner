//! The simplest wave.

use std::f64::consts::TAU;

use crate::dsp::FAST_RATE;

/// A pitch in hertz that nobody hears. A wave that is too high for the sample rate
/// would come back as a lower one, which is known as aliasing.
const TOO_HIGH: f64 = 40_000.0;

/// A sine wave that starts at 0, so that it doesn't click.
#[derive(Clone)]
pub(super) struct Sine {
    /// How far it is on its way up and down, from 0 to 1.
    turn: f64,
}

impl Sine {
    pub(super) fn new() -> Self {
        Self { turn: 0.0 }
    }

    /// The next sample at the higher rate.
    pub(super) fn next(&mut self, hertz: f64) -> f64 {
        let sample = libm::sin(TAU * self.turn);
        self.turn = (self.turn + hertz.min(TOO_HIGH) / FAST_RATE).fract();
        sample
    }
}
