//! One strip of the mixer: a track, a bus or the master.

use std::{sync::Arc, vec};

use crate::{
    audio::{BLOCK, BLOCK_TIME, Block, Delay, Frame, SILENCE, Time},
    clip::Clip,
    control::Control,
    sound::{Effect, Instrument, Note, Voice},
};

/// Sound comes in at the top of a strip, goes through the effects one by one, and then
/// through the fader.
///
/// An effect that looks ahead makes everything after it late. `lag` says how many samples
/// late the sound is at each point, so that knobs can be read at the right time.
pub(crate) struct Strip {
    pub(crate) id: String,
    pub(crate) lag: Time,
    /// The sounds that are still to come, ordered by start.
    pub(crate) cues: vec::IntoIter<Cue>,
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

/// A sound and its place in the song.
pub(crate) struct Cue {
    pub(crate) start: Time,
    pub(crate) end: Time,
    pub(crate) gain: Control,
    pub(crate) sound: Sound,
}

/// What a cue plays. Its voice is only made when it starts, because a voice can need a lot
/// of memory and a song can have many thousands of them.
pub(crate) enum Sound {
    /// A note of a part, by its place there.
    Note(Arc<Part>, usize),
    Clip(Clip),
}

/// An instrument, and all the notes that it plays.
pub(crate) struct Part {
    pub(crate) instrument: Box<dyn Instrument>,
    pub(crate) notes: Vec<Note>,
}

/// A sound that has started.
pub(crate) struct Playing {
    start: Time,
    end: Time,
    gain: Control,
    voice: Box<dyn Voice>,
}

/// Sound that comes from an earlier strip.
pub(crate) struct Input {
    pub(crate) from: usize,
    pub(crate) gain: Control,
    pub(crate) wait: Delay,
}

/// An effect at its place in a strip.
pub(crate) struct Slot {
    pub(crate) lag: Time,
    pub(crate) effect: Box<dyn Effect>,
    pub(crate) sidechain: Option<Sidechain>,
}

/// An earlier strip that an effect listens to.
pub(crate) struct Sidechain {
    pub(crate) from: usize,
    pub(crate) wait: Delay,
}

pub(crate) struct Fader {
    pub(crate) lag: Time,
    pub(crate) gain: Control,
    pub(crate) pan: Control,
}

impl Strip {
    /// Works out the next block, once all earlier strips have worked out theirs.
    pub(crate) fn process(&mut self, now: Time, earlier: &[Self]) {
        let mut audio = SILENCE;
        self.play(now - self.lag, &mut audio);
        for input in &mut self.inputs {
            let block = input.wait.process(&earlier[input.from].output);
            add(&mut audio, &block, &input.gain.values(now - self.lag));
        }
        for slot in &mut self.effects {
            let heard = slot
                .sidechain
                .as_mut()
                .map(|chain| chain.wait.process(&earlier[chain.from].before_fader));
            slot.effect
                .process(now - slot.lag, &mut audio, heard.as_ref());
        }
        self.before_fader = audio;
        self.output = self.fader.process(now - self.fader.lag, &audio);
        self.aligned = self.wait.process(&self.output);
    }

    /// Adds the notes and clips that sound in the block from `start` onwards.
    fn play(&mut self, start: Time, audio: &mut Block) {
        let end = start + BLOCK_TIME;
        while self
            .cues
            .as_slice()
            .first()
            .is_some_and(|cue| cue.start < end)
        {
            self.playing.extend(self.cues.next().map(Cue::start));
        }
        for playing in &mut self.playing {
            playing.add_to(audio, start);
        }
        self.playing.retain(|playing| playing.end > end);
    }
}

impl Cue {
    fn start(self) -> Playing {
        Playing {
            start: self.start,
            end: self.end,
            gain: self.gain,
            voice: match self.sound {
                Sound::Note(part, index) => part.instrument.play(&part.notes, index),
                Sound::Clip(clip) => Box::new(clip),
            },
        }
    }
}

impl Playing {
    /// Adds what the voice plays in the block that starts at `start`.
    fn add_to(&mut self, audio: &mut Block, start: Time) {
        let place = |time: Time| usize::try_from(time - start).map_or(0, |at| at.min(BLOCK));
        let (from, to) = (place(self.start), place(self.end));
        if from < to {
            let mut block = SILENCE;
            let start = start.max(self.start);
            self.voice.process(start, &mut block[from..to]);
            let gains = self.gain.values(start);
            add(&mut audio[from..to], &block[from..to], &gains);
        }
    }
}

impl Fader {
    fn process(&self, start: Time, audio: &Block) -> Block {
        let (gains, pans) = (self.gain.values(start), self.pan.values(start));
        let mut output = *audio;
        for ((frame, gain), pan) in output.iter_mut().zip(gains).zip(pans) {
            // The squares of these add up to 2 at any pan. A sound that is the same on both
            // sides therefore keeps its power as it moves.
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
