//! A synthesiser, which is what most electronic music is made with.

mod filter;
mod formants;
mod oscillator;
mod tables;
mod wavetable;

use moonliner_engine::{BLOCK, Frame, Instrument, Note, SILENCE, Settings, Time, Voice};

use crate::{
    controls::{Dial, Envelope, UsualEnvelope, VelocityToLevel, seed},
    dsp::{Blocks, Decimator, FAST_BLOCK, Memo, Pan, Random, TIMES, ratio},
};
use filter::Filter;
use oscillator::Oscillator;

/// Two oscillators that go through two filters and an amplifier.
///
/// Each part reads its own settings, and keeps all that it needs while it plays. A note takes a fresh
/// copy of them.
#[derive(Clone)]
pub(crate) struct Synth {
    a: Oscillator,
    b: Oscillator,
    semitones: Dial,
    filters: [Filter; 2],
    path: Path,
    envelope: Envelope,
    level: Dial,
    velocity: VelocityToLevel,
    pan: Dial,
    seed: u64,
    ratio: Memo<f64, f64>,
    sides: Pan,
}

/// How the sound gets through the filters.
#[derive(Clone, Copy)]
enum Path {
    Series,
    Parallel,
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
            filters: [
                Filter::with_vowels(settings, "filter1"),
                Filter::new(settings, "filter2"),
            ],
            path: settings.choice(
                "filterRouting",
                "Whether the sound goes through one filter after the other, or through both side \
                 by side. Then each gets half of the sound, and one that is `off` lets its half \
                 through as it is.",
                &[("series", Path::Series), ("parallel", Path::Parallel)],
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

    /// Adds the block of a note from `start` onwards to `out`, in which there are `times` samples
    /// for each one that is heard.
    fn add_to(&mut self, out: &mut [Frame], note: &Note, start: Time, times: u8) {
        let mut hertz = note.frequency.values(start);
        for (hertz, semitones) in hertz.iter_mut().zip(self.semitones.values(start)) {
            *hertz *= self.ratio.get(semitones, ratio);
        }
        let a = self.a.settle(start, &hertz);
        let b = self.b.settle(start, &hertz);
        self.a.add_to(out, start, times, &a);
        self.b.add_to(out, start, times, &b);

        let [first, second] = &mut self.filters;
        match self.path {
            Path::Series => {
                first.process(out, start, times);
                second.process(out, start, times);
            }
            Path::Parallel => {
                let mut other = [[0.0; 2]; FAST_BLOCK];
                let other = &mut other[..out.len()];
                other.copy_from_slice(out);
                first.process(out, start, times);
                second.process(other, start, times);
                for (frame, other) in out.iter_mut().zip(other) {
                    *frame = [0, 1].map(|side| f64::midpoint(frame[side], other[side]));
                }
            }
        }

        let envelope = self.envelope.values(start, note.end);
        let levels = self.level.values(start);
        let [left, right] = self.sides.sides(&self.pan.values(start));
        let velocities = self.velocity.levels(start, &[note.velocity; BLOCK]);
        for (i, frames) in out.chunks_exact_mut(times.into()).enumerate() {
            let gain = envelope[i] * levels[i] * velocities[i];
            let sides = [left[i] * gain, right[i] * gain];
            for frame in frames {
                *frame = [frame[0] * sides[0], frame[1] * sides[1]];
            }
        }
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
        let is_driven = synth.filters.iter().any(Filter::is_driven);
        Box::new(SynthVoice {
            synth,
            note: note.clone(),
            decimator: is_driven.then(Decimator::new),
            blocks: Blocks::new(start),
        })
    }
}

/// Plays a note.
struct SynthVoice {
    synth: Synth,
    note: Note,
    /// Makes room for overtones that aren't in the waves.
    decimator: Option<Decimator>,
    blocks: Blocks,
}

impl Voice for SynthVoice {
    fn process(&mut self, _: Time, out: &mut [Frame]) {
        let mut play = |start, times, out: &mut [Frame]| {
            self.synth.add_to(out, &self.note, start, times);
        };
        self.blocks.fill(out, |start| match &mut self.decimator {
            None => {
                let mut block = SILENCE;
                play(start, 1, &mut block);
                block
            }
            Some(decimator) => decimator.process(start, |start, frames| play(start, TIMES, frames)),
        });
    }
}
