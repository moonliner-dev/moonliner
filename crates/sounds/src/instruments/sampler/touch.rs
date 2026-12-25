//! How hard notes are played.

use std::ops::RangeInclusive;

use moonliner_engine::{BLOCK, Settings, Time};

use crate::controls::{Dial, VelocityToLevel};

/// Turns the velocity of notes into how loud they are, and into the recordings that they play.
#[derive(Clone)]
pub(super) struct Touch {
    to_level: VelocityToLevel,
    /// How much harder all notes are played, if there is a knob for it.
    dynamics: Option<Dial>,
}

impl Touch {
    pub(super) fn new(settings: &mut Settings<'_>, usual: f64) -> Self {
        Self {
            to_level: VelocityToLevel::new(settings, usual),
            dynamics: None,
        }
    }

    /// Lets a knob play all notes harder or softer.
    pub(super) fn with_dynamics(mut self, settings: &mut Settings<'_>) -> Self {
        self.dynamics = Some(Dial::new(
            settings,
            "dynamics",
            "How much harder all notes are played, or softer below 0. This is added to the \
             velocity, and changes the tone as well as the level if there are recordings of soft \
             and hard notes. It can move while a note is held, so that strings swell.",
            0.0,
            -1.0..=1.0,
        ));
        self
    }

    /// The softest and the hardest that a note can get which is played this hard.
    pub(super) fn range(&self, [softest, hardest]: [f64; 2]) -> [f64; 2] {
        let dynamics = self.dynamics.as_ref().map(Dial::range);
        let (softer, harder) = dynamics.map_or((0.0, 0.0), RangeInclusive::into_inner);
        [softest + softer, hardest + harder].map(|velocity| velocity.clamp(0.0, 1.0))
    }

    /// How hard notes of these velocities are played in the block that starts at a time.
    pub(super) fn velocities(&mut self, start: Time, mut velocities: [f64; BLOCK]) -> [f64; BLOCK] {
        if let Some(dynamics) = &mut self.dynamics {
            for (velocity, harder) in velocities.iter_mut().zip(dynamics.values(start)) {
                *velocity = (*velocity + harder).clamp(0.0, 1.0);
            }
        }
        velocities
    }

    /// How loud notes are that are played this hard.
    pub(super) fn levels(&mut self, start: Time, velocities: &[f64; BLOCK]) -> [f64; BLOCK] {
        self.to_level.levels(start, velocities)
    }
}
