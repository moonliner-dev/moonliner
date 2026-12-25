//! Knobs that never click.

use std::ops::RangeInclusive;

use moonliner_engine::{BLOCK, Control, Settings, Time};

use crate::dsp::{Follower, Lag, Memo, octaves, ratio};

/// All the values that a knob can have.
pub(crate) type Range = RangeInclusive<f64>;

/// The frequencies that can be heard, in hertz.
pub(crate) const LOWEST: f64 = 20.0;
pub(crate) const HIGHEST: f64 = 20_000.0;

/// Seconds that it takes to turn a dial from one end to the other.
pub(crate) const TURN: f64 = 0.002;

/// Seconds that the sharpness of a filter takes to get most of the way, however short that is.
pub(crate) const SHARPEN: f64 = 0.02;

/// A knob for a sound that is already playing. When it jumps, this takes up to 2 ms to get there,
/// because a sound that jumps clicks.
#[derive(Clone)]
pub(crate) struct Dial {
    knob: Control,
    follower: Follower,
    /// Takes the place of the follower in a slow dial, with the seconds that it takes.
    lag: Option<(Lag, f64)>,
    /// The dial turns by semitones, counted from 1.
    semitones: Memo<f64, f64>,
    values: Memo<f64, f64>,
}

impl Dial {
    /// A dial that turns by the same ratio in the same time, which suits a frequency.
    pub(crate) fn ratio(
        settings: &mut Settings<'_>,
        name: &str,
        about: &str,
        usual: f64,
        range: Range,
    ) -> Self {
        let ends = [*range.start(), *range.end()].map(semitones);
        Self {
            knob: settings.ratio(name, about, usual, range),
            follower: Follower::new(ends, TURN),
            lag: None,
            semitones: Memo::new(),
            values: Memo::new(),
        }
    }

    /// Takes a moment for a small jump as well. This suits the sharpness of a filter, which holds
    /// sound that would otherwise burst out of it.
    pub(crate) fn slowly(mut self, seconds: f64) -> Self {
        let first = semitones(self.knob.at(0));
        self.lag = Some((Lag::at(first), seconds));
        self
    }

    /// The lowest and the highest value that the knob can have in the song.
    pub(crate) fn range(&self) -> Range {
        self.knob.range()
    }

    /// The values in the block that starts at a time. Each call goes on where the one before
    /// stopped.
    pub(crate) fn values(&mut self, start: Time) -> [f64; BLOCK] {
        let mut places = self.knob.values(start);
        places = places.map(|value| self.semitones.get(value, semitones));
        match &mut self.lag {
            Some((lag, seconds)) => {
                places = places.map(|place| lag.towards(place, *seconds));
            }
            None => self.follower.follow(&mut places),
        }
        places.map(|semitones| self.values.get(semitones, ratio))
    }
}

/// How many semitones a value is above 1.
fn semitones(value: f64) -> f64 {
    12.0 * octaves(value, 1.0)
}
