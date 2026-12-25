//! Turning a score into audio.

use moonliner_score::{Problems, ValidScore};

use crate::{
    audio::{BLOCK, BLOCK_TIME, Block, SILENCE, Time},
    builder::Builder,
    library::{Library, Recordings},
    strip::Strip,
};

/// Renders a score from start to finish.
///
/// It is an iterator over the blocks of the finished mix. While it runs, the sound of each
/// track and bus is there as well. It knows how many blocks are left, and it stops for
/// good when it is dropped.
///
/// The audio goes on after the song for as long as any sound could last. To end it sooner, use
/// [`until_silent`](Self::until_silent) or [`until_end`](Self::until_end). It can go above full
/// level if a track is turned up, or if many loud notes play at once.
pub struct Renderer {
    /// Each strip comes after all that it gets sound from. The master is the last.
    strips: Vec<Strip>,
    now: Time,
    /// When the song is over, and when everything has rung out.
    song_end: Time,
    end: Time,
}

impl Renderer {
    /// Gets ready to render a score.
    ///
    /// # Errors
    ///
    /// Returns everything in the score that doesn't fit the instruments, the effects and
    /// the recordings.
    pub fn new(
        score: &ValidScore,
        library: &Library,
        recordings: &Recordings,
    ) -> Result<Self, Problems> {
        let song = Builder::new(score, library, recordings).build()?;
        let mut renderer = Self {
            strips: song.strips,
            now: 0,
            song_end: song.lead + song.length,
            end: song.lead.saturating_add(song.end),
        };
        while renderer.now < song.lead {
            renderer.render();
        }
        Ok(renderer)
    }

    /// The sound of a track or a bus in the block that was rendered last, after its volume
    /// and pan. If there are no sends and nothing happens in the master, all sounds that go
    /// to the master add up to the mix.
    #[must_use]
    pub fn source(&self, id: &str) -> Option<&Block> {
        let strip = self.strips.iter().find(|strip| strip.id == id)?;
        Some(&strip.aligned)
    }

    /// How many samples of the song are still to come.
    pub(crate) fn left(&self) -> Time {
        self.song_end - self.now
    }

    fn render(&mut self) -> Block {
        for i in 0..self.strips.len() {
            let (earlier, rest) = self.strips.split_at_mut(i);
            rest[0].process(self.now, earlier);
        }
        self.now += BLOCK_TIME;
        self.strips.last().map_or(SILENCE, |master| master.aligned)
    }
}

impl Iterator for Renderer {
    type Item = Block;

    fn next(&mut self) -> Option<Block> {
        (self.now < self.end).then(|| self.render())
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let left = usize::try_from(self.end - self.now)
            .unwrap_or(0)
            .div_ceil(BLOCK);
        (left, Some(left))
    }
}

impl ExactSizeIterator for Renderer {}
