//! A synthesiser, which is what most electronic music is made with.

mod dial;
mod filter;
mod formants;
mod lfo;
mod modulator;
mod noise;
mod oscillator;
mod routing;
mod sub;
mod tables;
mod wavetable;

use moonliner_engine::{Frame, Instrument, Note, SILENCE, Settings, Time, Voice};

use crate::{
    controls::{
        Dial, Envelope, Mode, Phrase, PhraseBlock, Phrasing, UsualEnvelope, VelocityToLevel, seed,
    },
    dsp::{
        Blocks, Decimator, FAST_BLOCK, FLAT_Q, FilterShape, Memo, Pan, Random, StateVariable,
        TIMES, ratio, slower,
    },
};
use dial::RoutedDial;
use filter::Filter;
use modulator::Modulation;
use noise::Noise;
use oscillator::Oscillator;
use routing::{EnvelopesAndLfos, Source, Sources};
use sub::Sub;

/// Where a filter starts to take away what is too low to hear, in hertz. An oscillator that is
/// changed by another gets such a part. If it never moves, it is known as a DC offset. With many
/// voices it wobbles, which would move a speaker for nothing and make a driven filter pump.
const TOO_LOW: f64 = 20.0;

/// Two oscillators, a sub and noise that go through two filters and an amplifier.
///
/// Envelopes, oscillators that are too slow to hear and the note itself can move almost every
/// dial. Each part reads its own settings, and keeps all that it needs while it plays. A note takes
/// a fresh copy of them.
#[derive(Clone)]
pub(crate) struct Synth {
    phrasing: Phrasing,
    a: Oscillator,
    b: Oscillator,
    modulation: Modulation,
    high_pass: StateVariable,
    sub: Sub,
    noise: Noise,
    semitones: RoutedDial,
    filters: [Filter; 2],
    path: Path,
    envelope: Envelope,
    level: RoutedDial,
    velocity: VelocityToLevel,
    pan: RoutedDial,
    free: EnvelopesAndLfos,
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
            phrasing: Phrasing::new(settings, Mode::Poly, seed),
            a: Oscillator::new(settings, "a", 1.0),
            b: Oscillator::new(settings, "b", 0.0),
            modulation: Modulation::new(settings),
            high_pass: StateVariable::new(),
            sub: Sub::new(settings),
            noise: Noise::new(settings),
            semitones: RoutedDial::plain(
                settings,
                &Source::NOT_VELOCITY,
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
            level: {
                let about = "How loud every note is. Notes that play at once add up, and at the usual \
                             level four of them have room.";
                let dial = Dial::new(settings, "level", about, 0.25, 0.0..=1.0);
                // The velocity has a setting of its own for this.
                RoutedDial::new(settings, dial, &Source::NOT_VELOCITY, "level", 1.0)
            },
            velocity: VelocityToLevel::new(settings, 1.0),
            pan: RoutedDial::plain(
                settings,
                &Source::NOT_VELOCITY,
                "pan",
                "Where the whole synth is, from the left at -1 to the right at 1.",
                0.0,
                -1.0..=1.0,
            ),
            free: EnvelopesAndLfos::new(settings, seed),
            seed,
            ratio: Memo::new(),
            sides: Pan::new(),
        }
    }

    /// Adds a block of a voice to `out`, in which there are `times` samples for each one that
    /// is heard.
    fn add_to(&mut self, out: &mut [Frame], phrase: &PhraseBlock, times: u8) {
        let sources = &mut Sources::new(&mut self.free, phrase);
        let mut hertz = phrase.hertz;
        for (hertz, semitones) in hertz.iter_mut().zip(self.semitones.values(sources)) {
            *hertz *= self.ratio.get(semitones, ratio);
        }
        let a = self.a.settle(sources, &hertz);
        let b = self.b.settle(sources, &hertz);
        let modulator = self
            .modulation
            .is_used()
            .then(|| self.modulation.listen_to(&mut self.b, &b, sources));
        self.a.add_to(out, sources, times, &a, modulator.as_ref());
        if modulator.is_some() {
            for frame in out.iter_mut() {
                let (hertz, high_pass) = (slower(TOO_LOW), FilterShape::HighPass);
                *frame = self.high_pass.process(*frame, high_pass, hertz, FLAT_Q);
            }
        }
        self.b.add_to(out, sources, times, &b, None);
        if !self.sub.is_direct() {
            self.sub.add_to(out, sources, times, &hertz);
        }
        self.noise.add_to(out, sources, times);

        let [first, second] = &mut self.filters;
        match self.path {
            Path::Series => {
                first.process(out, sources, times);
                second.process(out, sources, times);
            }
            Path::Parallel => {
                let mut other = [[0.0; 2]; FAST_BLOCK];
                let other = &mut other[..out.len()];
                other.copy_from_slice(out);
                first.process(out, sources, times);
                second.process(other, sources, times);
                for (frame, other) in out.iter_mut().zip(other) {
                    *frame = [0, 1].map(|side| f64::midpoint(frame[side], other[side]));
                }
            }
        }

        if self.sub.is_direct() {
            self.sub.add_to(out, sources, times, &hertz);
        }

        let envelope = self.envelope.values(phrase.start, phrase.end);
        let levels = self.level.values(sources);
        let [left, right] = self.sides.sides(&self.pan.values(sources));
        let velocities = self.velocity.levels(phrase.start, &phrase.velocities);
        for (i, frames) in out.chunks_exact_mut(times.into()).enumerate() {
            let gain = envelope[i] * levels[i] * velocities[i] * phrase.fades[i];
            let sides = [left[i] * gain, right[i] * gain];
            for frame in frames {
                *frame = [frame[0] * sides[0], frame[1] * sides[1]];
            }
        }
    }
}

impl Instrument for Synth {
    fn end(&self, notes: &[Note], index: usize) -> Time {
        let over = |phrase: &Phrase| self.envelope.over(phrase.start(), phrase.end);
        self.phrasing.end(notes, index, over)
    }

    fn play(&self, notes: &[Note], index: usize) -> Box<dyn Voice> {
        self.phrasing.voice(notes, index, |phrase| {
            let start = notes[index].start;
            let mut synth = self.clone();
            let mut random = Random::of(&notes[index], self.seed);
            let is_modulated = synth.modulation.is_used();
            synth.a.start(&mut random, is_modulated);
            synth.b.start(&mut random, is_modulated);
            synth.noise.start(&mut random);
            let last = notes[notes.len() - 1].start;
            synth.free.start(start, last, &mut random);
            let is_driven = synth.filters.iter().any(Filter::is_driven);
            let needs_room = is_driven || is_modulated;
            SynthVoice {
                synth,
                phrase,
                decimator: needs_room.then(Decimator::new),
                blocks: Blocks::new(start),
            }
        })
    }
}

/// Plays a phrase.
struct SynthVoice {
    synth: Synth,
    phrase: Phrase,
    /// Makes room for overtones that aren't in the waves.
    decimator: Option<Decimator>,
    blocks: Blocks,
}

impl Voice for SynthVoice {
    fn process(&mut self, _: Time, out: &mut [Frame]) {
        let mut play = |start, times, out: &mut [Frame]| {
            self.synth.add_to(out, &self.phrase.play(start), times);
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
