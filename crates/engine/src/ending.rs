//! Where the audio of a song ends.

use std::mem;

use crate::{
    audio::{BLOCK_TIME, Block, Frame, samples},
    renderer::Renderer,
};

/// What never gets louder than this counts as silence, which is -90 dB.
const SILENT: f64 = 3.162_277_660_168_379e-5;

impl Renderer {
    /// The rest of the mix, until everything has faded to less than -90 dB.
    ///
    /// By itself, a renderer goes on for as long as any sound could last, and most are silent long
    /// before that. Nothing is left out before the end of the song, or between two echoes.
    pub fn until_silent(self) -> impl Iterator<Item = Frame> {
        let mut left = self.left();
        let blocks = self.scan(Vec::new(), move |silent, block| {
            let is_over = left <= 0;
            left -= BLOCK_TIME;
            silent.push(block);
            // The silence is only heard if something comes after it.
            Some(if is_over && is_silent(&block) {
                Vec::new()
            } else {
                mem::take(silent)
            })
        });
        blocks.flatten().flatten()
    }

    /// The rest of the mix, until exactly the end of the song. It fades out in the last seconds,
    /// because a sound that is cut off clicks.
    pub fn until_end(self, fade_seconds: f64) -> impl Iterator<Item = Frame> {
        let fade = f64::from(samples(fade_seconds).max(1));
        let left = (0..self.left()).rev();
        left.zip(self.flatten()).map(move |(left, frame)| {
            let gain = (f64::from(left) / fade).min(1.0);
            frame.map(|sample| sample * gain)
        })
    }
}

fn is_silent(block: &Block) -> bool {
    block.iter().flatten().all(|sample| sample.abs() < SILENT)
}
