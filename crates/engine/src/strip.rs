//! One strip of the mixer: a track, a bus or the master.

use std::vec;

use crate::{
    audio::{BLOCK, BLOCK_TIME, Block, Delay, Frame, SILENCE, Sample},
    control::Control,
    sound::{Effect, Voice},
};

/// Sound comes in at the top of a strip, goes through the effects one by one, and then
/// through the fader.
///
/// An effect that looks ahead makes everything after it late. `lag` says how many samples
/// late the sound is at each point, so that knobs can be read at the right time.
pub(crate) struct Strip {
    pub(crate) id: String,
    pub(crate) lag: Sample,
    /// The voices that haven't started, ordered by start.
    pub(crate) waiting: vec::IntoIter<Playing>,
    pub(crate) playing: Vec<Playing>,
    pub(crate) inputs: Vec<Input>,
    pub(crate) effects: Vec<Slot>,
    pub(crate) fader: Fader,
    /// The sound between the effects and the fader, which sidechains hear.
    pub(crate) before_fader: Block,
    pub(crate) output: Block,
    /// Holds the output back until everything else has caught up.
    pub(crate) wait: Delay,
    /// The output in time with that of all the other strips.
    pub(crate) aligned: Block,
}

/// A voice at its place in the song.
pub(crate) struct Playing {
    pub(crate) start: Sample,
    pub(crate) gain: Control,
    pub(crate) voice: Box<dyn Voice>,
}

/// Sound that comes from an earlier strip.
pub(crate) struct Input {
    pub(crate) from: usize,
    pub(crate) gain: Control,
    pub(crate) wait: Delay,
}

/// An effect at its place in a strip.
pub(crate) struct Slot {
    pub(crate) lag: Sample,
    pub(crate) effect: Box<dyn Effect>,
    pub(crate) sidechain: Option<Sidechain>,
}

/// An earlier strip that an effect listens to.
pub(crate) struct Sidechain {
    pub(crate) from: usize,
    pub(crate) wait: Delay,
}

pub(crate) struct Fader {
    pub(crate) lag: Sample,
    pub(crate) gain: Control,
    pub(crate) pan: Control,
}

impl Strip {
    /// Works out the next block, once all earlier strips have worked out theirs.
    pub(crate) fn process(&mut self, now: Sample, earlier: &[Self]) {
        let start = now - self.lag;
        let mut audio = SILENCE;
        for input in &mut self.inputs {
            let block = input.wait.process(&earlier[input.from].output);
            add(&mut audio, &block, &input.gain.values(start));
        }
        while let [next, ..] = self.waiting.as_slice()
            && next.start < start + BLOCK_TIME
        {
            self.playing.extend(self.waiting.next());
        }
        for playing in &mut self.playing {
            playing.add_to(&mut audio, start);
        }
        self.playing
            .retain(|playing| playing.voice.end() > start + BLOCK_TIME);

        for slot in &mut self.effects {
            let heard = slot
                .sidechain
                .as_mut()
                .map(|chain| chain.wait.process(&earlier[chain.from].before_fader));
            slot.effect
                .process(now - slot.lag, &mut audio, heard.as_ref());
        }
        self.before_fader = audio;
        self.output = self.fader.process(now, &audio);
        self.aligned = self.wait.process(&self.output);
    }
}

impl Playing {
    /// Adds what the voice plays in the block that starts at `start`.
    fn add_to(&mut self, audio: &mut Block, start: Sample) {
        let place = |time: Sample| usize::try_from(time - start).map_or(0, |at| at.min(BLOCK));
        let (from, to) = (place(self.start), place(self.voice.end()));
        if from < to {
            let mut block = SILENCE;
            let start = start.max(self.start);
            self.voice.process(start, &mut block[from..to]);
            add(
                &mut audio[from..to],
                &block[from..to],
                &self.gain.values(start),
            );
        }
    }
}

impl Fader {
    fn process(&self, now: Sample, audio: &Block) -> Block {
        let start = now - self.lag;
        let (gains, pans) = (self.gain.values(start), self.pan.values(start));
        let mut output = *audio;
        for ((frame, gain), pan) in output.iter_mut().zip(gains).zip(pans) {
            // The two always add up to the same power, so a sound doesn't get louder or
            // softer as it moves. In the middle both are 1.
            let sides = [(1.0 - pan).sqrt(), (1.0 + pan).sqrt()];
            for (sample, side) in frame.iter_mut().zip(sides) {
                *sample *= gain * side;
            }
        }
        output
    }
}

/// Adds some sound to another, frame by frame, each multiplied by its gain.
fn add(sum: &mut [Frame], sound: &[Frame], gains: &[f64; BLOCK]) {
    for ((sum, frame), gain) in sum.iter_mut().zip(sound).zip(gains) {
        for (sum, sample) in sum.iter_mut().zip(frame) {
            *sum += sample * gain;
        }
    }
}
