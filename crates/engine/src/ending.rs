//! Where the audio of a song ends.

use std::mem;

use crate::{
    audio::{BLOCK_TIME, Block, Frame, Time, samples},
    renderer::Renderer,
};

/// What never gets louder than this counts as silence, which is -90 dB.
const SILENT: f64 = 3.162_277_660_168_379e-5;

/// Seconds of silence after which nothing more is expected. The time between two echoes is far
/// shorter, and the silence has to be kept until it is known whether something comes after it.
const LONGEST_SILENCE: f64 = 60.0;

/// Listens for the end of a song, which is when everything after it has faded to less than -90 dB.
///
/// Nothing is left out before the end of the song, or between two echoes. After a minute of
/// silence, no other echo is expected.
pub struct Ending {
    /// Samples until the song is over.
    left: Time,
    /// Samples since the last sound after that.
    silence: Time,
}

impl Ending {
    /// Starts to listen where a renderer is.
    #[must_use]
    pub fn new(renderer: &Renderer) -> Self {
        Self {
            left: renderer.left(),
            silence: 0,
        }
    }

    /// Listens to the next block. Returns whether it belongs to the song. A block that doesn't is
    /// only heard if one that does comes after it.
    pub fn hear(&mut self, block: &Block) -> bool {
        let is_heard = self.left > 0 || !is_silent(block);
        self.left = self.left.saturating_sub(BLOCK_TIME);
        self.silence = if is_heard {
            0
        } else {
            self.silence.saturating_add(BLOCK_TIME)
        };
        is_heard
    }

    /// Whether nothing more is expected.
    #[must_use]
    pub fn is_over(&self) -> bool {
        self.silence >= samples(LONGEST_SILENCE)
    }
}

impl Renderer {
    /// The rest of the mix, until its [`Ending`].
    ///
    /// By itself, a renderer goes on for as long as any sound could last, and most are silent long
    /// before that.
    pub fn until_silent(self) -> impl Iterator<Item = Frame> {
        let mut ending = Ending::new(&self);
        let blocks = self.scan(Vec::new(), move |silent, block| {
            silent.push(block);
            if ending.hear(&block) {
                return Some(mem::take(silent));
            }
            // The silence is only heard if something comes after it.
            (!ending.is_over()).then(Vec::new)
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
