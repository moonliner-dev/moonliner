//! Hitting a drum.

use moonliner_engine::{BLOCK, Control, Settings, Time};

use crate::{
    controls::{Phrase, Range},
    dsp::{MIDDLE_C, Random, gain, ratio},
};

/// How much quieter a hit can be than the others in decibels, and how far its pitch can be from
/// theirs in semitones.
const QUIETER: f64 = 3.0;
const FURTHER: f64 = 0.5;

/// A knob that says how a drum is hit.
pub(super) fn per_hit(
    settings: &mut Settings<'_>,
    name: &str,
    about: &str,
    usual: f64,
    range: Range,
) -> Control {
    let about = format!("{about} Each hit keeps the value that it starts with.");
    settings.number(name, &about, usual, range)
}

/// The knob that says how different two hits are.
pub(super) fn variation(settings: &mut Settings<'_>, usual: f64) -> Control {
    per_hit(
        settings,
        "variation",
        "How different each hit is from the others in level, pitch and noise. At 0 they are all \
         the same, as on a drum machine that plays recordings. More of it keeps fast notes from \
         sounding like a machine gun.",
        usual,
        0.0..=1.0,
    )
}

/// How a drum is hit this time.
pub(crate) struct Hit {
    pub(super) start: Time,
    /// How long the drum rings if nothing stops it.
    pub(super) seconds: f64,
    /// How loud the hit is. The square makes soft notes fall away as they do on a real drum.
    pub(super) level: f64,
    pub(super) pitch: Pitch,
    /// For all else that is different.
    pub(super) random: Random,
}

/// The pitch of a hit, which moves if the note slides.
pub(crate) struct Pitch {
    phrase: Phrase,
    /// How many times higher this hit is than the others.
    tune: f64,
}

impl Hit {
    /// Notes with the same seed get the same noise, unless there is some variation.
    pub(super) fn new(phrase: Phrase, seconds: f64, variation: &Control, seed: u64) -> Self {
        let note = phrase.first_note();
        let amount = variation.at(note.start);
        let mut random = if amount > 0.0 {
            Random::of(note, seed)
        } else {
            Random::new(seed)
        };
        let quieter = QUIETER * amount * random.next().abs();
        let further = FURTHER * amount * random.next();
        Self {
            start: note.start,
            seconds,
            level: note.velocity * note.velocity * gain(-quieter),
            pitch: Pitch {
                tune: ratio(further),
                phrase,
            },
            random,
        }
    }
}

impl Pitch {
    /// The pitch of the note in hertz in the next block, for a drum that plays it.
    pub(super) fn hertz(&mut self, start: Time) -> [f64; BLOCK] {
        self.phrase.play(start).hertz.map(|hertz| hertz * self.tune)
    }

    /// How many times higher the note lets a drum sound that has a pitch of its own. Note 60 plays
    /// it as it is set.
    pub(super) fn times_higher(&mut self, start: Time) -> [f64; BLOCK] {
        self.hertz(start).map(|hertz| hertz / MIDDLE_C)
    }
}
