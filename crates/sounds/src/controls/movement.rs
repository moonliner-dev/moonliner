//! The slow movement of an effect.

use std::f64::consts::TAU;

use moonliner_engine::{Block, Control, SILENCE, Settings, Time};

use super::{GLIDE, Pace};
use crate::dsp::Lag;

/// A wave that is too slow to hear, and moves something else. This is known as a low-frequency
/// oscillator.
///
/// It starts with the song and depends on nothing but the time, so it is always the same.
pub(crate) struct Movement {
    pace: Pace,
    /// How far the right speaker is ahead, where 1 is half a wave.
    width: Control,
    ahead: Lag,
    /// How often the wave has gone up and down since the start of the song.
    turns: Option<f64>,
}

impl Movement {
    /// Takes the usual values of `rateHz`, `cycleTicks` and `width`.
    pub(crate) fn new(settings: &mut Settings<'_>, rate: f64, cycle: f64, width: f64) -> Self {
        // Anything faster would be a tone of its own.
        let pace = Pace::new(settings, "", (rate, 0.01..=10.0), (cycle, 240.0..=61_440.0));
        let width = settings.number(
            "width",
            "How differently the two speakers move. At 0 the sound stays in the middle, and at 1 \
             one side goes up while the other goes down, which sounds the widest.",
            width,
            0.0..=1.0,
        );
        Self {
            pace,
            ahead: Lag::at(width.at(0)),
            width,
            turns: None,
        }
    }

    /// The next values for each speaker, from -1 to 1.
    pub(crate) fn values(&mut self, start: Time) -> Block {
        let (steps, widths) = (self.pace.steps(start), self.width.values(start));
        // An effect can start before the song, and has to be at 0 when the song starts.
        let mut turns = self.turns.unwrap_or(steps[0] * f64::from(start));
        let mut values = SILENCE;
        for ((value, step), width) in values.iter_mut().zip(steps).zip(widths) {
            let ahead = self.ahead.towards(width, GLIDE) / 2.0;
            *value = [turns, turns + ahead].map(|turns| libm::sin(TAU * turns));
            turns += step;
        }
        self.turns = Some(turns);
        values
    }
}
