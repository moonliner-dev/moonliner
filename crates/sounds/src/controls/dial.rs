//! Knobs that never click.

use std::ops::RangeInclusive;

use moonliner_engine::{BLOCK, Control, Settings, Time};

use crate::dsp::{Follower, Lag, Memo, gain, octaves, ratio};

/// All the values that a knob can have.
pub(crate) type Range = RangeInclusive<f64>;

/// The frequencies that can be heard, in hertz.
pub(crate) const LOWEST: f64 = 20.0;
pub(crate) const HIGHEST: f64 = 20_000.0;

/// Seconds that it takes to turn a dial from one end to the other.
pub(crate) const TURN: f64 = 0.002;

/// Seconds that a slow dial takes to get most of the way, however short that is. The sharpness of a
/// filter takes longer, because a filter rings for longer the sharper it is.
pub(crate) const GLIDE: f64 = 0.005;
pub(crate) const SHARPEN: f64 = 0.02;

/// A knob for a sound that is already playing. When it jumps, this takes up to 2 ms to get there,
/// because a sound that jumps clicks.
#[derive(Clone)]
pub(crate) struct Dial {
    knob: Control,
    /// The lowest and the highest value on the scale.
    range: [f64; 2],
    follower: Follower,
    /// Takes the place of the follower in a slow dial, with the seconds that it takes.
    lag: Option<(Lag, f64)>,
    scale: Scale,
}

/// What a dial turns by evenly.
#[derive(Clone)]
enum Scale {
    Linear,
    /// Semitones, counted from 1.
    Ratio {
        semitones: Memo<f64, f64>,
        values: Memo<f64, f64>,
    },
    /// How many times louder a sound gets, where the knob has decibels.
    Gain(Memo<f64, f64>),
}

impl Dial {
    pub(crate) fn new(
        settings: &mut Settings<'_>,
        name: &str,
        about: &str,
        usual: f64,
        range: Range,
    ) -> Self {
        let ends = [*range.start(), *range.end()];
        let knob = settings.number(name, about, usual, range);
        Self::of(knob, ends, Scale::Linear)
    }

    /// A dial that turns by the same ratio in the same time, which suits a frequency.
    pub(crate) fn ratio(
        settings: &mut Settings<'_>,
        name: &str,
        about: &str,
        usual: f64,
        range: Range,
    ) -> Self {
        let ends = [*range.start(), *range.end()].map(semitones);
        let knob = settings.ratio(name, about, usual, range);
        let scale = Scale::Ratio {
            semitones: Memo::new(),
            values: Memo::new(),
        };
        Self::of(knob, ends, scale)
    }

    /// A slow dial in decibels, whose values are how many times louder the sound gets. It gets to
    /// silence and back as evenly as to any other level.
    pub(crate) fn gain(
        settings: &mut Settings<'_>,
        name: &str,
        about: &str,
        usual: f64,
        range: Range,
    ) -> Self {
        let Self { knob, range, .. } = Self::new(settings, name, about, usual, range);
        Self::of(knob, range.map(gain), Scale::Gain(Memo::new())).slowly(GLIDE)
    }

    fn of(knob: Control, range: [f64; 2], scale: Scale) -> Self {
        Self {
            knob,
            range,
            follower: Follower::new(range, TURN),
            lag: None,
            scale,
        }
    }

    /// Takes a moment for a small jump as well. This suits the gain and the sharpness of a filter,
    /// which holds sound that would otherwise burst out of it.
    pub(crate) fn slowly(mut self, seconds: f64) -> Self {
        let first = self.knob.at(0);
        let lag = Lag::at(match self.scale {
            Scale::Linear => first,
            Scale::Ratio { .. } => semitones(first),
            Scale::Gain(_) => gain(first),
        });
        self.lag = Some((lag, seconds));
        self
    }

    /// Turns by the same amount in the same time, while its knob still moves by ratio along a curve.
    /// This suits a sharpness that an envelope adds to.
    pub(crate) fn evenly(self) -> Self {
        Self::of(self.knob, self.range.map(ratio), Scale::Linear)
    }

    /// The lowest and the highest value that the knob can have in the song.
    pub(crate) fn range(&self) -> Range {
        self.knob.range()
    }

    /// The values in the block that starts at a time. Each call goes on where the one before
    /// stopped.
    pub(crate) fn values(&mut self, start: Time) -> [f64; BLOCK] {
        self.moved_values(start, |_| {})
    }

    /// The same if something else moves the dial as well. It gets the values as they are on the
    /// scale, which are semitones if the dial turns by ratio. The dial still stays in its range.
    pub(crate) fn moved_values(
        &mut self,
        start: Time,
        turn: impl FnOnce(&mut [f64; BLOCK]),
    ) -> [f64; BLOCK] {
        let mut places = self.knob.values(start);
        match &mut self.scale {
            Scale::Linear => {}
            Scale::Ratio {
                semitones: memo, ..
            } => places = places.map(|value| memo.get(value, semitones)),
            Scale::Gain(memo) => places = places.map(|db| memo.get(db, gain)),
        }
        turn(&mut places);
        let [lowest, highest] = self.range;
        places = places.map(|place| place.clamp(lowest, highest));
        match &mut self.lag {
            Some((lag, seconds)) => {
                places = places.map(|place| lag.towards(place, *seconds));
            }
            None => self.follower.follow(&mut places),
        }
        if let Scale::Ratio { values, .. } = &mut self.scale {
            places = places.map(|semitones| values.get(semitones, ratio));
        }
        places
    }
}

/// How many semitones a value is above 1.
fn semitones(value: f64) -> f64 {
    12.0 * octaves(value, 1.0)
}
