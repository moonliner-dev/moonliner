//! Playing a song once, from start to end.

use std::collections::BTreeMap;

use moonliner_engine::{BLOCK, Block, Ending, Library, Recordings, Renderer};
use moonliner_report::{Ears, Report};
use moonliner_score::{Problems, ValidScore};

use crate::wav::rounded;

/// How many blocks there are in a piece. A program in another language can then ask for each piece
/// without losing time on the way.
const BLOCKS: usize = 64;

/// The frames in each piece but the last.
pub(crate) const PIECE: usize = BLOCKS * BLOCK;

pub(crate) struct Performance {
    renderer: Renderer,
    /// Who listens, until everything was played.
    ears: Option<Ears>,
    pub(crate) report: Option<Report>,
    /// The last piece.
    pub(crate) mix: Vec<[f32; 2]>,
    pub(crate) sources: BTreeMap<String, Vec<[f32; 2]>>,
    ending: Ending,
    /// Where the last piece ends, and where the silence starts, in frames.
    pub(crate) position: usize,
    pub(crate) heard: usize,
}

impl Performance {
    pub(crate) fn new(
        score: &ValidScore,
        library: &Library,
        recordings: &Recordings,
    ) -> Result<Self, Problems> {
        let order = score.mixing_order().into_iter();
        let sources = order.map(|source| (source.id(score).to_owned(), Vec::new()));
        let renderer = Renderer::new(score, library, recordings)?;
        Ok(Self {
            ending: Ending::new(&renderer),
            renderer,
            ears: Some(Ears::new(score, library, recordings)?),
            report: None,
            mix: Vec::with_capacity(PIECE),
            sources: sources.collect(),
            position: 0,
            heard: 0,
        })
    }

    /// The most frames that can still come.
    pub(crate) fn left(&self) -> usize {
        if self.ending.is_over() {
            0
        } else {
            self.renderer.len() * BLOCK
        }
    }

    /// Plays the next piece. Returns whether there was one.
    pub(crate) fn play(&mut self) -> bool {
        if self.left() == 0 {
            return false;
        }
        self.mix.clear();
        for source in self.sources.values_mut() {
            source.clear();
        }
        for _ in 0..BLOCKS {
            let Some(block) = self.renderer.next() else {
                break;
            };
            self.hear(&block);
        }
        if self.left() == 0 {
            self.report = self.ears.take().map(Ears::report);
        }
        true
    }

    /// Keeps the block that was rendered last.
    fn hear(&mut self, block: &Block) {
        if let Some(ears) = &mut self.ears {
            ears.hear(&self.renderer, block);
        }
        self.mix.extend(block.map(|frame| frame.map(rounded)));
        for (id, audio) in &mut self.sources {
            let heard = self.renderer.source(id).into_iter().flatten();
            audio.extend(heard.map(|frame| frame.map(rounded)));
        }
        self.position += BLOCK;
        if self.ending.hear(block) {
            self.heard = self.position;
        }
    }
}
