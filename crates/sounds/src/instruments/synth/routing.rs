//! What moves what.

use moonliner_engine::{BLOCK, Control, Settings, Time};

use super::lfo::Lfo;
use crate::{
    controls::{Envelope, PhraseBlock, UsualEnvelope, named},
    dsp::{MIDDLE_C, Memo, Random, octaves},
};

/// Something that can move a dial.
#[derive(Clone, Copy)]
pub(super) enum Source {
    /// How hard the note is played.
    Velocity,
    /// How high the note is.
    Key,
    /// A random number for each note.
    Chance,
    Envelope1,
    Envelope2,
    Lfo1,
    Lfo2,
}

impl Source {
    pub(super) const ALL: [Self; 7] = [
        Self::Velocity,
        Self::Key,
        Self::Chance,
        Self::Envelope1,
        Self::Envelope2,
        Self::Lfo1,
        Self::Lfo2,
    ];

    /// All but the velocity, for what nobody expects to change when a note is played harder.
    pub(super) const NOT_VELOCITY: [Self; 6] = [
        Self::Key,
        Self::Chance,
        Self::Envelope1,
        Self::Envelope2,
        Self::Lfo1,
        Self::Lfo2,
    ];

    /// The velocity, and what moves by itself.
    pub(super) const VELOCITY_AND_FREE: [Self; 5] = [
        Self::Velocity,
        Self::Envelope1,
        Self::Envelope2,
        Self::Lfo1,
        Self::Lfo2,
    ];

    /// What moves by itself.
    pub(super) const FREE: [Self; 4] = [Self::Envelope1, Self::Envelope2, Self::Lfo1, Self::Lfo2];

    /// The first part of the names of its settings, and what an amount of it does to a dial.
    fn describe(self) -> (&'static str, &'static str) {
        match self {
            Self::Envelope1 => ("envelope1", "What envelope 1 adds at its highest."),
            Self::Envelope2 => ("envelope2", "What envelope 2 adds at its highest."),
            Self::Lfo1 => (
                "lfo1",
                "What LFO 1 adds at its highest and takes away at its lowest.",
            ),
            Self::Lfo2 => (
                "lfo2",
                "What LFO 2 adds at its highest and takes away at its lowest.",
            ),
            Self::Velocity => ("velocity", "What full velocity adds."),
            Self::Key => (
                "key",
                "What each octave above middle C adds and each below takes away.",
            ),
            Self::Chance => (
                "chance",
                "What chance adds or takes away at most, for each note.",
            ),
        }
    }
}

/// How far a source moves a dial.
#[derive(Clone)]
pub(super) struct Route {
    pub(super) source: Source,
    /// In the unit of the dial.
    pub(super) amount: Control,
}

impl Route {
    /// The routes from some sources to a dial, such as `lfo1ToAPosition`. Those that are never
    /// used are left out.
    pub(super) fn all(
        settings: &mut Settings<'_>,
        sources: &[Source],
        dial: &str,
        furthest: f64,
    ) -> Vec<Self> {
        let routes = sources.iter().map(|&source| {
            let (name, about) = source.describe();
            let name = named(&format!("{name}To"), dial);
            let amount = settings.number(&name, about, 0.0, -furthest..=furthest);
            Self { source, amount }
        });
        routes
            .filter(|route| route.amount.range() != (0.0..=0.0))
            .collect()
    }
}

/// What moves by itself while a note plays.
#[derive(Clone)]
pub(super) struct EnvelopesAndLfos {
    envelopes: [Envelope; 2],
    lfos: [Lfo; 2],
    /// How many octaves a frequency is above middle C.
    octaves: Memo<f64, f64>,
}

impl EnvelopesAndLfos {
    pub(super) fn new(settings: &mut Settings<'_>, seed: u64) -> Self {
        // This is like a pluck.
        let usual_envelope = UsualEnvelope {
            attack_seconds: 0.005,
            release_seconds: 0.3,
            sustain: 0.0,
            ..UsualEnvelope::default()
        };
        Self {
            envelopes: [1, 2].map(|number| {
                let (part, it) = (format!("envelope{number}"), format!("envelope {number}"));
                Envelope::new(settings, &part, &it, &usual_envelope, 0.0)
            }),
            lfos: [1, 2].map(|number| Lfo::new(settings, number, seed)),
            octaves: Memo::new(),
        }
    }

    /// Gets ready for a note that starts at `start`. No later one starts after `last`.
    pub(super) fn start(&mut self, start: Time, last: Time, random: &mut Random) {
        for lfo in &mut self.lfos {
            lfo.start(start, last, random);
        }
    }
}

/// Everything that can move a dial in one block.
pub(super) struct Sources<'a> {
    free: &'a mut EnvelopesAndLfos,
    pub(super) phrase: &'a PhraseBlock,
    /// The values of every source that has been used in this block.
    values: [Option<[f64; BLOCK]>; Source::ALL.len()],
}

impl<'a> Sources<'a> {
    pub(super) fn new(free: &'a mut EnvelopesAndLfos, phrase: &'a PhraseBlock) -> Self {
        Self {
            free,
            phrase,
            values: [None; Source::ALL.len()],
        }
    }

    /// The values of a source. It only runs while something uses it.
    pub(super) fn values(&mut self, source: Source) -> [f64; BLOCK] {
        if let Some(values) = self.values[source as usize] {
            return values;
        }
        let PhraseBlock { start, end, .. } = *self.phrase;
        let EnvelopesAndLfos {
            envelopes,
            lfos,
            octaves: above_middle_c,
        } = &mut *self.free;
        let values = match source {
            Source::Velocity => self.phrase.velocities,
            Source::Key => self
                .phrase
                .hertz
                .map(|hertz| above_middle_c.get(hertz, |hertz| octaves(hertz, MIDDLE_C))),
            Source::Chance => self.phrase.chances,
            Source::Envelope1 => envelopes[0].values(start, end),
            Source::Envelope2 => envelopes[1].values(start, end),
            Source::Lfo1 => lfos[0].values(start),
            Source::Lfo2 => lfos[1].values(start),
        };
        self.values[source as usize] = Some(values);
        values
    }
}
