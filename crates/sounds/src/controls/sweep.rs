//! A second sound that is a little late, and whose pitch goes slowly up and down.
//!
//! The chorus and the flanger are both made of it, as in J. Dattorro, [*Effect design, part 2:
//! Delay-line modulation and
//! chorus*](https://ccrma.stanford.edu/~dattorro/EffectDesignPart2.pdf).

use moonliner_engine::{Block, Control, SAMPLE_RATE, SILENCE, Time};

use super::{GLIDE, Movement};
use crate::dsp::{Lag, Line};

/// Says how late the second sound is.
pub(crate) struct Sweep {
    /// Seconds that it is late in the middle of the wave.
    delay: Control,
    /// How far that goes up and down, where 1 is down to nothing and up to twice as much.
    depth: Control,
    movement: Movement,
    late: Lag,
    reach: Lag,
}

impl Sweep {
    pub(crate) fn new(movement: Movement, delay: Control, depth: Control) -> Self {
        Self {
            late: Lag::at(delay.at(0)),
            reach: Lag::at(delay.at(0) * depth.at(0)),
            delay,
            depth,
            movement,
        }
    }

    /// How many samples ago what each speaker plays went in.
    pub(crate) fn ages(&mut self, start: Time) -> Block {
        let (delays, depths) = (self.delay.values(start), self.depth.values(start));
        let waves = self.movement.values(start);
        let mut ages = SILENCE;
        for (i, age) in ages.iter_mut().enumerate() {
            let late = self.late.towards(delays[i], GLIDE);
            let reach = self.reach.towards(delays[i] * depths[i], GLIDE);
            *age = waves[i].map(|wave| (late + reach * wave) * f64::from(SAMPLE_RATE));
        }
        ages
    }

    /// The most seconds that the second sound is ever late.
    pub(crate) fn longest(&self) -> f64 {
        self.delay.range().end() * (1.0 + self.depth.range().end())
    }

    /// A line that remembers the sound for as long as that.
    pub(crate) fn line(&self) -> Line<2> {
        Line::new(self.longest() * f64::from(SAMPLE_RATE))
    }
}
