//! What the velocity of a note does to its level.

use moonliner_engine::{BLOCK, Settings, Time};

use super::Dial;

/// Makes soft notes quieter, by as much as its knob says.
#[derive(Clone)]
pub(crate) struct VelocityToLevel(Dial);

impl VelocityToLevel {
    pub(crate) fn new(settings: &mut Settings<'_>, usual: f64) -> Self {
        Self(Dial::new(
            settings,
            "velocityToLevel",
            "How much quieter a soft note is. At 0 all notes are equally loud, and at 1 the level \
             is the square of the velocity.",
            usual,
            0.0..=1.0,
        ))
    }

    /// The levels in the block that starts at a time, for notes that are played this hard.
    pub(crate) fn levels(&mut self, start: Time, velocities: &[f64; BLOCK]) -> [f64; BLOCK] {
        let mut levels = self.0.values(start);
        for (level, velocity) in levels.iter_mut().zip(velocities) {
            *level = 1.0 - *level * (1.0 - velocity * velocity);
        }
        levels
    }
}
