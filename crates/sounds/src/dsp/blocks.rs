//! Working in blocks that start with the note.

use moonliner_engine::{BLOCK, Block, Frame, SILENCE, Time};

/// The length of a block as a time.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap,
    reason = "it is small"
)]
pub(crate) const BLOCK_TIME: Time = BLOCK as Time;

/// Hands out a sound that is made a whole block at a time.
///
/// The first block starts with the note, and not with a block of the engine. A note then sounds
/// the same wherever in a song it is.
pub(crate) struct Blocks {
    block: Block,
    /// How much of the block has been handed out.
    played: usize,
    /// When the next block starts.
    next: Time,
}

impl Blocks {
    pub(crate) fn new(start: Time) -> Self {
        Self {
            block: SILENCE,
            played: BLOCK,
            next: start,
        }
    }

    /// Fills `out` with what comes next. `make` makes the block that starts at a time.
    pub(crate) fn fill(&mut self, out: &mut [Frame], mut make: impl FnMut(Time) -> Block) {
        for frame in out {
            if self.played == BLOCK {
                self.block = make(self.next);
                self.next += BLOCK_TIME;
                self.played = 0;
            }
            *frame = self.block[self.played];
            self.played += 1;
        }
    }
}
