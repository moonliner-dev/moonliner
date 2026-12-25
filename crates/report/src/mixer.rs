//! The way of each sound through the mixer, and how much of it arrives in the mix.

use std::{iter, mem};

use moonliner_engine::{Block, SILENCE};
use moonliner_meters::{Ear, Excitation, PLACES};
use moonliner_score::{Source, Timeline, Track, ValidScore};

use crate::{places::Line, report::Kind};

/// Instruments of Moonliner that play drums.
const DRUMS: [&str; 9] = [
    "kick", "snare", "clap", "rim", "hat", "cymbal", "cowbell", "tom", "shaker",
];

/// Those of them that can also play a bass or a melody.
const TUNED_DRUMS: [&str; 2] = ["kick", "cowbell"];

/// A drum that plays more pitches than this plays a tune.
const DRUM_PITCHES: usize = 2;

/// The ear needn't listen to what never gets louder than this, which is -100 dB.
const UNHEARD: f32 = 1e-5;

/// All tracks and buses, each before the buses that its sound goes to.
pub(crate) struct Mixer(Vec<Strip>);

pub(crate) struct Strip {
    pub(crate) id: String,
    pub(crate) source: Source,
    pub(crate) kind: Kind,
    /// The bus that the sound goes to, or `None` for the master.
    output: Option<usize>,
    /// The buses that get a copy, and its volume in decibels.
    sends: Vec<(usize, Line)>,
    /// Whether this is a bus that gets nothing but copies.
    pub(crate) is_echo: bool,
    /// The buses that this sound reaches and that only get copies, such as a reverb. What they play
    /// belongs to it as well, so it doesn't count as something that hides it.
    echoes: Vec<usize>,
}

impl Mixer {
    pub(crate) fn new(score: &ValidScore) -> Self {
        let timeline = Timeline::new(score);
        let order = score.mixing_order();
        let place = |id: &str| order.iter().position(|source| source.id(score) == id);
        let output = |source: &Source| source.channel(score).output.as_deref().and_then(place);
        let outputs: Vec<_> = order.iter().map(output).collect();
        let sends = |strip: usize| {
            let sends = order[strip].channel(score).sends.iter();
            sends.filter_map(|send| Some((place(&send.to)?, &send.gain_db)))
        };
        let is_echo = |bus: usize| !outputs.contains(&Some(bus));
        let reached = |strip: usize| {
            let mut reached = vec![strip];
            let mut next = 0;
            while let Some(&strip) = reached.get(next) {
                for bus in sends(strip).map(|(bus, _)| bus).chain(outputs[strip]) {
                    if !reached.contains(&bus) {
                        reached.push(bus);
                    }
                }
                next += 1;
            }
            reached.split_off(1)
        };
        let strips = order.iter().enumerate().map(|(i, &source)| Strip {
            id: source.id(score).to_owned(),
            source,
            kind: match source {
                Source::Track(track) if is_drum(&score.tracks[track]) => Kind::Drums,
                Source::Bus(_) => Kind::Bus,
                Source::Track(_) | Source::AudioTrack(_) => Kind::Music,
            },
            output: outputs[i],
            sends: sends(i)
                .map(|(bus, gain_db)| (bus, Line::new(gain_db, &timeline)))
                .collect(),
            is_echo: matches!(source, Source::Bus(_)) && is_echo(i),
            echoes: reached(i).into_iter().filter(|&bus| is_echo(bus)).collect(),
        });
        Self(strips.collect())
    }

    pub(crate) fn strips(&self) -> &[Strip] {
        &self.0
    }

    /// Where the sound of a strip goes at a time in seconds, and how much of its power.
    pub(crate) fn ways(&self, strip: usize, seconds: f64) -> impl Iterator<Item = (usize, f64)> {
        let Strip { sends, output, .. } = &self.0[strip];
        let copies = sends.iter().map(move |(bus, gain_db)| {
            let gain = libm::exp10(gain_db.at(seconds) / 10.0);
            (*bus, gain)
        });
        copies.chain(output.map(|bus| (bus, 1.0)))
    }

    /// The power of all that goes into each bus, given that of each strip.
    pub(crate) fn inputs<const N: usize>(
        &self,
        powers: &[[f64; N]],
        seconds: f64,
    ) -> Vec<[f64; N]> {
        let mut inputs = vec![[0.0; N]; powers.len()];
        for (strip, power) in powers.iter().enumerate() {
            for (bus, gain) in self.ways(strip, seconds) {
                add(&mut inputs[bus], &power.map(|power| power * gain));
            }
        }
        inputs
    }

    /// How much of each sound arrives at the master without the echoes, given the power that each
    /// strip puts out in some ranges. What a bus puts out is shared out among all that goes into
    /// it, by their power.
    pub(crate) fn arrivals<const N: usize>(
        &self,
        powers: &[[f64; N]],
        seconds: f64,
    ) -> Vec<[f64; N]> {
        let inputs = self.inputs(powers, seconds);
        let mut arrived = powers.to_vec();
        for (i, power) in powers.iter().enumerate().rev() {
            let mut shares = [if self.0[i].output.is_none() { 1.0 } else { 0.0 }; N];
            for (bus, gain) in self
                .ways(i, seconds)
                .filter(|&(bus, _)| !self.0[bus].is_echo)
            {
                for range in 0..N {
                    if inputs[bus][range] > 0.0 {
                        shares[range] += gain * arrived[bus][range] / inputs[bus][range];
                    }
                }
            }
            for ((arrived, power), share) in arrived[i].iter_mut().zip(power).zip(shares) {
                *arrived = power * share;
            }
        }
        arrived
    }

    /// The power of all that goes into the master, given that of each strip.
    pub(crate) fn sum<const N: usize>(&self, powers: &[[f64; N]]) -> [f64; N] {
        let strips = self.0.iter().zip(powers);
        let last = strips.filter(|(strip, _)| strip.output.is_none());
        last.fold([0.0; N], |mut sum, (_, power)| {
            add(&mut sum, power);
            sum
        })
    }

    /// All that plays at the same time as a sound and isn't its own echo.
    pub(crate) fn others(
        &self,
        strip: usize,
        arrivals: &[Excitation],
        sum: &Excitation,
    ) -> Excitation {
        let mut others = *sum;
        for &own in iter::once(&strip).chain(&self.0[strip].echoes) {
            for (others, own) in others.iter_mut().zip(&arrivals[own]) {
                // Rounding could leave less than nothing.
                *others = (*others - own).max(0.0);
            }
        }
        others
    }

    /// Everything that could hide a sound: all other tracks, and the echoes that aren't its own.
    pub(crate) fn rivals(&self, strip: usize) -> impl Iterator<Item = usize> {
        let is_mixed = |bus| self.0.iter().any(|strip| strip.output == Some(bus));
        (0..self.0.len()).filter(move |&other| {
            other != strip && !is_mixed(other) && !self.0[strip].echoes.contains(&other)
        })
    }

    /// A strip and all the buses that its sound goes through.
    pub(crate) fn way(&self, strip: usize) -> impl Iterator<Item = usize> {
        iter::successors(Some(strip), |&strip| self.0[strip].output)
    }

    /// What goes into the master.
    pub(crate) fn before_master<'a>(&self, source: impl Fn(&str) -> &'a Block) -> Block {
        let mut sum = SILENCE;
        for strip in self.0.iter().filter(|strip| strip.output.is_none()) {
            for (sum, frame) in sum.iter_mut().zip(source(&strip.id)) {
                add(sum, frame);
            }
        }
        sum
    }
}

fn is_drum(track: &Track) -> bool {
    let name = track.instrument.name.as_str();
    let mut pitches: Vec<f64> = track.notes.iter().map(|note| note.pitch).collect();
    pitches.sort_by(f64::total_cmp);
    pitches.dedup();
    DRUMS.contains(&name) && !(TUNED_DRUMS.contains(&name) && pitches.len() > DRUM_PITCHES)
}

fn add<const N: usize>(sum: &mut [f64; N], part: &[f64; N]) {
    for (sum, part) in sum.iter_mut().zip(part) {
        *sum += part;
    }
}

/// The sound of one strip as it comes in.
pub(crate) struct Input {
    /// The last frames, as many as the ear hears at a time.
    window: Vec<[f32; 2]>,
    /// The energy of the left side, the right side and both in mono since the start of the piece.
    energies: [f64; 3],
}

impl Input {
    pub(crate) fn new() -> Self {
        Self {
            window: vec![[0.0; 2]; Ear::WINDOW],
            energies: [0.0; 3],
        }
    }

    /// Takes in a block that starts this many frames after the last step of the ear.
    pub(crate) fn add(&mut self, block: &Block, at: usize) {
        let start = Ear::WINDOW - Ear::STEP + at;
        for (heard, frame) in self.window[start..].iter_mut().zip(block) {
            #[expect(
                clippy::cast_possible_truncation,
                reason = "the ear reads 32-bit samples"
            )]
            let single = frame.map(|sample| sample as f32);
            *heard = single;
            let [left, right] = frame;
            let middle = (left + right) / 2.0;
            add(
                &mut self.energies,
                &[left * left, right * right, 2.0 * middle * middle],
            );
        }
    }

    /// These energies since this was last called.
    pub(crate) fn energies(&mut self) -> [f64; 3] {
        mem::take(&mut self.energies)
    }

    /// What the ear hears now, and moves on to the next step.
    pub(crate) fn hear(&mut self, ear: &Ear) -> Excitation {
        let mut samples = self.window.iter().flatten();
        let heard = if samples.all(|sample| sample.abs() < UNHEARD) {
            [0.0; PLACES]
        } else {
            ear.hear(&self.window)
        };
        self.window.copy_within(Ear::STEP.., 0);
        heard
    }
}
