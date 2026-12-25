//! The sound of a voice.

use std::array::from_fn;

use moonliner_engine::{Block, Frame, SAMPLE_RATE, Time, Voice};

use super::{
    low_pass::LowPass,
    player::Player,
    speed::{self, Speed},
};
use crate::{
    controls::{Envelope, Phrase, VelocityToLevel},
    dsp::Blocks,
};

/// Seconds that the sound takes to rise where a note starts in the middle of a recording, and to
/// fade where it stops there. It would click without this.
const RISE: f64 = 0.0005;
const FALL: f64 = 0.005;

/// Plays a sound in blocks.
pub(super) struct SamplerVoice {
    blocks: Blocks,
    sound: SamplerSound,
}

/// All that makes the sound of a voice.
pub(super) struct SamplerSound {
    pub(super) phrase: Phrase,
    pub(super) player: Player,
    /// The pitch in hertz that is heard in the recording.
    pub(super) root: f64,
    pub(super) speed: Speed,
    pub(super) low_pass: LowPass,
    /// How the sound comes and goes, and when it starts to fade.
    pub(super) envelope: Envelope,
    pub(super) let_go: Time,
    pub(super) velocity: VelocityToLevel,
    /// When the sound starts and stops, if that is in the middle of the recording.
    pub(super) rises_from: Option<Time>,
    pub(super) falls_until: Option<Time>,
}

impl SamplerVoice {
    pub(super) fn new(sound: SamplerSound, start: Time) -> Self {
        Self {
            blocks: Blocks::new(start),
            sound,
        }
    }
}

impl Voice for SamplerVoice {
    fn process(&mut self, _: Time, out: &mut [Frame]) {
        self.blocks.fill(out, |start| self.sound.block(start));
    }
}

impl SamplerSound {
    /// The block that starts at a time.
    fn block(&mut self, start: Time) -> Block {
        let mut played = self.phrase.play(start);
        self.speed.tune(start, &mut played.hertz);
        let root = self.root;
        let mut block = played
            .hertz
            .map(|hertz| self.player.next(speed::of(hertz, root)));
        self.low_pass.process(start, &mut block);

        let levels = self.velocity.levels(start, &played.velocities);
        let envelope = self.envelope.values(start, self.let_go);
        let mut now = start;
        from_fn(|i| {
            let gain = levels[i] * envelope[i] * played.fades[i] * self.edge(now);
            now += 1;
            block[i].map(|sample| sample * gain)
        })
    }

    /// How loud the sound is where it cuts into the recording, from 0 to 1.
    fn edge(&self, now: Time) -> f64 {
        let way = |time: Time, seconds: f64| {
            (f64::from(time) / (seconds * f64::from(SAMPLE_RATE))).clamp(0.0, 1.0)
        };
        let rise = self.rises_from.map_or(1.0, |start| way(now - start, RISE));
        let fall = self.falls_until.map_or(1.0, |end| way(end - now, FALL));
        rise * fall
    }
}
