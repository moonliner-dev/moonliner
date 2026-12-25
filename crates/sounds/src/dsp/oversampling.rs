//! Oversampling, which makes room for overtones.
//!
//! What presses, multiplies or cuts a sound adds overtones without end. Those above half the sample
//! rate would come back as lower tones that have nothing to do with the music, which is known as
//! aliasing. At four times the rate most of them have a place of their own, and are taken away
//! again on the way back.

use std::{array, sync::OnceLock};

use moonliner_engine::{BLOCK, Block, Frame, SAMPLE_RATE, SILENCE, Time};

use super::{BLOCK_TIME, windowed_sinc};

/// How many samples there are for each one that is heard.
pub(crate) const TIMES: u8 = 4;

/// How many of them there are in a second.
pub(crate) const FAST_RATE: f64 = SAMPLE_RATE as f64 * TIMES as f64;

/// A frequency for a filter that works at the higher rate. To the filter, more samples in a
/// second are the same as a lower frequency.
pub(crate) fn slower(hertz: f64) -> f64 {
    hertz / f64::from(TIMES)
}

/// `TIMES` as a number of samples.
const STEPS: usize = TIMES as usize;

/// How many samples there are in a block at the higher rate.
pub(crate) const FAST_BLOCK: usize = BLOCK * STEPS;

/// How many samples that are heard the filter between the two rates needs to see on each side.
///
/// This anti-aliasing filter lets everything up to 20 kHz through, and takes 85 dB off what is
/// above 28 kHz. What is in between ends up above 20 kHz, where nobody hears it.
const SIDE: u8 = 17;

/// How many samples it needs to see at once, at the usual rate and at the higher one.
const SEEN: usize = 2 * SIDE as usize + 1;
const SEEN_FAST: usize = 2 * SIDE as usize * STEPS + 1;

/// How round the ends of the filter are, which is 0.1102 (90 - 8.7).
const BETA: f64 = 8.959;

/// How much each sample at the higher rate counts. All together count as much as one.
fn weights() -> &'static [f64; SEEN_FAST] {
    static WEIGHTS: OnceLock<[f64; SEEN_FAST]> = OnceLock::new();
    WEIGHTS.get_or_init(|| {
        let weights = array::from_fn(|i| {
            #[expect(clippy::cast_precision_loss, reason = "it is small")]
            let distance = i as f64 / f64::from(TIMES) - f64::from(SIDE);
            windowed_sinc(distance, SIDE.into(), BETA)
        });
        let sum: f64 = weights.iter().sum();
        weights.map(|weight| weight / sum)
    })
}

fn weigh<'a>(
    frames: impl Iterator<Item = &'a Frame>,
    weights: impl Iterator<Item = &'a f64>,
) -> Frame {
    let mut sum = [0.0; 2];
    for (frame, weight) in frames.zip(weights) {
        sum[0] += frame[0] * weight;
        sum[1] += frame[1] * weight;
    }
    sum
}

/// Brings a sound to the higher rate.
#[derive(Clone)]
pub(crate) struct Upsampler {
    /// The last frames that went in, from old to new.
    input: [Frame; SEEN],
}

impl Upsampler {
    /// How many samples later the sound comes out.
    pub(crate) const LATENCY: u8 = SIDE;

    pub(crate) fn new() -> Self {
        Self {
            input: [[0.0; 2]; SEEN],
        }
    }

    /// Takes in the next frame, and returns those that are heard in its time.
    pub(crate) fn process(&mut self, frame: Frame) -> [Frame; STEPS] {
        self.input.rotate_left(1);
        self.input[SEEN - 1] = frame;
        array::from_fn(|step| {
            // Only one in four of the samples that the filter sees is there on the way up.
            let weights = weights().iter().skip(step).step_by(STEPS);
            let between = weigh(self.input.iter().rev(), weights);
            between.map(|sample| sample * f64::from(TIMES))
        })
    }
}

/// Lets an effect work at the higher rate.
pub(crate) struct Oversampler {
    upsampler: Upsampler,
    /// The last frames of the effect, from old to new.
    output: [Frame; SEEN_FAST + STEPS - 1],
}

impl Oversampler {
    /// How many samples later the sound comes out. The way up and the way down each need one
    /// side of the filter.
    pub(crate) const LATENCY: u8 = 2 * SIDE;

    pub(crate) fn new() -> Self {
        Self {
            upsampler: Upsampler::new(),
            output: [[0.0; 2]; SEEN_FAST + STEPS - 1],
        }
    }

    /// Sends a frame through an effect.
    pub(crate) fn process(&mut self, frame: Frame, effect: impl FnMut(Frame) -> Frame) -> Frame {
        self.output.rotate_left(STEPS);
        let newest = self.upsampler.process(frame).map(effect);
        self.output[SEEN_FAST - 1..].copy_from_slice(&newest);
        weigh(self.output.iter(), weights().iter())
    }
}

/// Brings a note that is played at the higher rate back to the usual one.
pub(crate) struct Decimator {
    /// The samples that are still needed.
    held: Vec<Frame>,
    has_started: bool,
}

impl Decimator {
    pub(crate) fn new() -> Self {
        Self {
            // Before the note there is silence.
            held: vec![[0.0; 2]; usize::from(SIDE) * STEPS],
            has_started: false,
        }
    }

    /// The next block that is heard, which starts at `start`. `play` gets a time and a silent
    /// block at the higher rate to add its sound to. It is always asked for sound a block ahead
    /// of time, and so nothing comes out late.
    pub(crate) fn process(
        &mut self,
        start: Time,
        mut play: impl FnMut(Time, &mut [Frame]),
    ) -> Block {
        let mut add = |start| {
            let end = self.held.len();
            self.held.resize(end + FAST_BLOCK, [0.0; 2]);
            play(start, &mut self.held[end..]);
        };
        if !self.has_started {
            self.has_started = true;
            add(start);
        }
        add(start + BLOCK_TIME);

        let mut block = SILENCE;
        for (i, frame) in block.iter_mut().enumerate() {
            *frame = weigh(self.held[i * STEPS..].iter(), weights().iter());
        }
        self.held.drain(..FAST_BLOCK);
        block
    }
}
