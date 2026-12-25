//! The moment in which the stick hits the drum.

use moonliner_engine::{Frame, Settings, Time};

use super::{Fall, Hiss, Hit};
use crate::{controls::Dial, dsp::TIMES};

/// How long the click is in seconds, and how narrow.
const LENGTH: f64 = 0.02;
const Q: f64 = 0.7;

/// How loud the loudest click is, which leaves room for the drum below it.
const LOUDNESS: f64 = 0.8;

/// The knobs of a click.
pub(super) struct ClickKnobs {
    level: Dial,
    hertz: Dial,
}

/// A click that is being heard.
pub(super) struct Click {
    level: Dial,
    hertz: Dial,
    hiss: Hiss,
    fall: Fall,
}

impl ClickKnobs {
    pub(super) fn new(settings: &mut Settings<'_>, level: f64, hertz: f64) -> Self {
        Self {
            level: Dial::new(
                settings,
                "clickLevel",
                "How loud the click is at the start. It helps the drum to be heard on small \
                 speakers and in a full mix.",
                level,
                0.0..=1.0,
            ),
            hertz: Dial::ratio(
                settings,
                "clickHz",
                "What the click sounds like. 1000 is a knock on wood, 3000 the snap of a stick, \
                 and 10000 only a tick.",
                hertz,
                200.0..=16_000.0,
            ),
        }
    }

    pub(super) fn start(&self, hit: &mut Hit) -> Click {
        Click {
            level: self.level.clone(),
            hertz: self.hertz.clone(),
            hiss: Hiss::new(hit.random.split()),
            fall: Fall::new(LENGTH, 1.0),
        }
    }
}

impl Click {
    /// Adds the click to the next block at the higher rate.
    pub(super) fn add_to(&mut self, start: Time, out: &mut [Frame]) {
        let (levels, hertz) = (self.level.values(start), self.hertz.values(start));
        for (i, frames) in out.chunks_exact_mut(TIMES.into()).enumerate() {
            for frame in frames {
                let level = LOUDNESS * levels[i] * self.fall.next();
                let click = self.hiss.next(hertz[i], Q, 0.0);
                *frame = [0, 1].map(|side| frame[side] + click[side] * level);
            }
        }
    }
}
