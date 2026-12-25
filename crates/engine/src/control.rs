//! Knobs as instruments and effects read them.

use std::{
    f64::consts::{LN_2, LN_10},
    sync::Arc,
};

use moonliner_score::{Knob, Tick, Timeline};

use crate::audio::{BLOCK, SAMPLE_RATE, Time};

/// A knob with a value for every sample. It is cheap to clone, so every voice can have its
/// own.
#[derive(Clone, Debug)]
pub struct Control(Movement);

#[derive(Clone, Debug)]
enum Movement {
    Still(f64),
    Moving {
        /// Corners of a line, as samples and heights. The line is level on both sides.
        corners: Arc<[(f64, f64)]>,
        scale: Scale,
    },
}

/// What the height of a line stands for.
#[derive(Clone, Copy, Debug)]
enum Scale {
    /// The value.
    Linear,
    /// The logarithm of the value. A straight line then changes the value by the same ratio
    /// in the same time, which is how the ear hears pitch and loudness.
    Logarithmic,
}

impl Control {
    /// The value of a knob. Its keys count from `origin`.
    pub(crate) fn number(knob: &Knob, origin: Tick, timeline: &Timeline) -> Self {
        Self::new(knob, origin, timeline, Scale::Linear, |value| value)
    }

    /// The same, but moving by the same ratio in the same time. The values must be above 0.
    pub(crate) fn ratio(knob: &Knob, origin: Tick, timeline: &Timeline) -> Self {
        Self::new(knob, origin, timeline, Scale::Logarithmic, libm::log)
    }

    /// The gain of a level in decibels. 0 dB is 1, and every 20 dB is a factor of 10.
    pub(crate) fn gain(knob: &Knob, origin: Tick, timeline: &Timeline) -> Self {
        Self::new(knob, origin, timeline, Scale::Logarithmic, |db| {
            db * LN_10 / 20.0
        })
    }

    /// The frequency in hertz of a pitch that is bent by some semitones. Pitch 69 is A at
    /// 440 Hz.
    pub(crate) fn frequency(pitch: f64, bend: &Knob, origin: Tick, timeline: &Timeline) -> Self {
        Self::new(bend, origin, timeline, Scale::Logarithmic, |bend| {
            libm::log(440.0) + (pitch + bend - 69.0) * LN_2 / 12.0
        })
    }

    fn new(
        knob: &Knob,
        origin: Tick,
        timeline: &Timeline,
        scale: Scale,
        height: impl Fn(f64) -> f64,
    ) -> Self {
        let mut corners = knob.corners();
        if let [(_, value)] = corners[..] {
            return Self(Movement::Still(scale.value(height(value))));
        }
        for (at, value) in &mut corners {
            *at = timeline.seconds(f64::from(origin) + *at) * f64::from(SAMPLE_RATE);
            *value = height(*value);
        }
        Self(Movement::Moving {
            corners: corners.into(),
            scale,
        })
    }

    /// The value at one moment, such as the start of a note.
    #[must_use]
    pub fn at(&self, time: Time) -> f64 {
        self.values(time)[0]
    }

    /// The values from a time onwards, one for each frame of a block.
    #[must_use]
    pub fn values(&self, start: Time) -> [f64; BLOCK] {
        let (corners, scale) = match &self.0 {
            Movement::Still(value) => return [*value; BLOCK],
            Movement::Moving { corners, scale } => (corners, scale),
        };
        let mut values = [0.0; BLOCK];
        let mut next = corners.partition_point(|&(at, _)| at <= f64::from(start));
        for (value, now) in values.iter_mut().zip((start..).map(f64::from)) {
            while corners.get(next).is_some_and(|&(at, _)| at <= now) {
                next += 1;
            }
            *value = scale.value(match (&corners[..next], &corners[next..]) {
                (&[.., (start, from)], &[(end, to), ..]) => {
                    from + (to - from) * (now - start) / (end - start)
                }
                (&[.., (_, level)], []) | ([], &[(_, level), ..]) => level,
                ([], []) => unreachable!("a knob has at least one key"),
            });
        }
        values
    }
}

impl Scale {
    fn value(self, height: f64) -> f64 {
        match self {
            Self::Linear => height,
            Self::Logarithmic => libm::exp(height),
        }
    }
}
