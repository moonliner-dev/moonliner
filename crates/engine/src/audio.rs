//! Audio as the engine handles it.

/// Audio samples in one second.
pub const SAMPLE_RATE: u32 = 48_000;

/// Frames in one block.
pub const BLOCK: usize = 64;

/// The same as a length of time.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap,
    reason = "it is small"
)]
pub(crate) const BLOCK_TIME: Sample = BLOCK as Sample;

/// One sample for the left speaker and one for the right, where 1 is full level.
pub type Frame = [f64; 2];

/// The piece of audio that the engine works on at a time.
///
/// Blocks always start at a multiple of [`BLOCK`], so the size of a block can never change
/// how a song sounds from one render to the next.
pub type Block = [Frame; BLOCK];

/// A block in which nothing sounds.
pub const SILENCE: Block = [[0.0; 2]; BLOCK];

/// A point in time or a length, counted in samples. The song starts at 0.
pub type Sample = i32;

/// A time in seconds as the closest whole number of samples.
#[must_use]
pub fn samples(seconds: f64) -> Sample {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "every time in a song is far below the limit"
    )]
    {
        libm::round(seconds * f64::from(SAMPLE_RATE)) as Sample
    }
}

/// Holds audio back by some samples.
pub(crate) struct Delay {
    /// The frames that are held back, as a ring.
    held: Vec<Frame>,
    /// The place of the oldest one.
    oldest: usize,
}

impl Delay {
    pub(crate) fn new(length: Sample) -> Self {
        Self {
            held: vec![[0.0; 2]; usize::try_from(length).unwrap_or(0)],
            oldest: 0,
        }
    }

    pub(crate) fn process(&mut self, block: &Block) -> Block {
        if self.held.is_empty() {
            return *block;
        }
        block.map(|mut frame| {
            std::mem::swap(&mut frame, &mut self.held[self.oldest]);
            self.oldest = (self.oldest + 1) % self.held.len();
            frame
        })
    }
}
