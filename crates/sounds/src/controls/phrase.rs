//! What a voice plays.

use moonliner_engine::{BLOCK, Note, Time};

use crate::dsp::Random;

/// The note that a voice plays.
pub(crate) struct Phrase {
    note: Note,
    chance: f64,
}

/// What a voice plays in one block.
pub(crate) struct PhraseBlock {
    /// When the block starts.
    pub(crate) start: Time,
    /// When the note is let go.
    pub(crate) end: Time,
    pub(crate) hertz: [f64; BLOCK],
    pub(crate) velocities: [f64; BLOCK],
    /// A random number for each note, from -1 to 1.
    pub(crate) chances: [f64; BLOCK],
}

impl Phrase {
    /// The seed is for the chance of the note.
    pub(crate) fn new(note: &Note, seed: u64) -> Self {
        Self {
            note: note.clone(),
            chance: Random::of(note, seed).next(),
        }
    }

    /// What is played in the block that starts at a time.
    pub(crate) fn play(&self, start: Time) -> PhraseBlock {
        PhraseBlock {
            start,
            end: self.note.end,
            hertz: self.note.frequency.values(start),
            velocities: [self.note.velocity; BLOCK],
            chances: [self.chance; BLOCK],
        }
    }
}
