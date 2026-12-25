//! A synthesiser, which is what most electronic music is made with.

mod formants;
mod oscillator;
mod tables;
mod wavetable;

use moonliner_engine::{BLOCK, Block, Frame, Instrument, Note, SILENCE, Settings, Time, Voice};

use crate::{
    controls::{Dial, Envelope, UsualEnvelope, VelocityToLevel, seed},
    dsp::{Blocks, Memo, Pan, Random, ratio},
};
use oscillator::Oscillator;

/// Two oscillators that go through an amplifier.
///
/// Each part reads its own settings, and keeps all that it needs while it plays. A note takes a fresh
/// copy of them.
#[derive(Clone)]
pub(crate) struct Synth {
    a: Oscillator,
    b: Oscillator,
    semitones: Dial,
    envelope: Envelope,
    level: Dial,
    velocity: VelocityToLevel,
    pan: Dial,
    seed: u64,
    ratio: Memo<f64, f64>,
    sides: Pan,
}

impl Synth {
    pub(crate) fn new(settings: &mut Settings<'_>) -> Self {
        // Any shorter attack would click.
        let shortest_attack = 0.0005;
        let usual_envelope = UsualEnvelope {
            attack_seconds: 0.005,
            ..UsualEnvelope::default()
        };
        let seed = seed(settings);
        Self {
            a: Oscillator::new(settings, "a", 1.0),
            b: Oscillator::new(settings, "b", 0.0),
            semitones: Dial::new(
                settings,
                "semitones",
                "How far the sound is above the note.",
                0.0,
                -48.0..=48.0,
            ),
            envelope: Envelope::new(settings, "", "the sound", &usual_envelope, shortest_attack),
            level: Dial::new(
                settings,
                "level",
                "How loud every note is. Notes that play at once add up, and at the usual level \
                 four of them have room.",
                0.25,
                0.0..=1.0,
            ),
            velocity: VelocityToLevel::new(settings, 1.0),
            pan: Dial::new(
                settings,
                "pan",
                "Where the whole synth is, from the left at -1 to the right at 1.",
                0.0,
                -1.0..=1.0,
            ),
            seed,
            ratio: Memo::new(),
            sides: Pan::new(),
        }
    }

    /// The block of a note that starts at a time.
    fn block(&mut self, note: &Note, start: Time) -> Block {
        let mut out = SILENCE;
        let mut hertz = note.frequency.values(start);
        for (hertz, semitones) in hertz.iter_mut().zip(self.semitones.values(start)) {
            *hertz *= self.ratio.get(semitones, ratio);
        }
        let a = self.a.settle(start, &hertz);
        let b = self.b.settle(start, &hertz);
        self.a.add_to(&mut out, start, &a);
        self.b.add_to(&mut out, start, &b);

        let envelope = self.envelope.values(start, note.end);
        let levels = self.level.values(start);
        let [left, right] = self.sides.sides(&self.pan.values(start));
        let velocities = self.velocity.levels(start, &[note.velocity; BLOCK]);
        for (i, frame) in out.iter_mut().enumerate() {
            let gain = envelope[i] * levels[i] * velocities[i];
            *frame = [frame[0] * left[i] * gain, frame[1] * right[i] * gain];
        }
        out
    }
}

impl Instrument for Synth {
    fn end(&self, notes: &[Note], index: usize) -> Time {
        self.envelope.over(notes[index].start, notes[index].end)
    }

    fn play(&self, notes: &[Note], index: usize) -> Box<dyn Voice> {
        let note = &notes[index];
        let start = note.start;
        let mut synth = self.clone();
        let mut random = Random::of(note, self.seed);
        synth.a.start(&mut random);
        synth.b.start(&mut random);
        Box::new(SynthVoice {
            synth,
            note: note.clone(),
            blocks: Blocks::new(start),
        })
    }
}

/// Plays a note.
struct SynthVoice {
    synth: Synth,
    note: Note,
    blocks: Blocks,
}

impl Voice for SynthVoice {
    fn process(&mut self, _: Time, out: &mut [Frame]) {
        let Self {
            synth,
            note,
            blocks,
        } = self;
        blocks.fill(out, |start| synth.block(note, start));
    }
}
