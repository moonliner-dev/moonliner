//! How notes follow each other.

use std::{
    collections::BTreeSet,
    f64::consts::PI,
    sync::{Arc, OnceLock},
};

use moonliner_engine::{BLOCK, Control, Frame, Note, SAMPLE_RATE, Settings, Time, Voice, samples};

use crate::dsp::{Follower, Random, octaves};

/// Seconds that a note takes to fade when the next one stops it.
const CUT: f64 = 0.002;

/// Seconds that a voice takes from the softest velocity to the hardest, if its notes are tied.
const TOUCH: f64 = 0.005;

/// What a note does to the ones before it, and how it slides in from them, which is known as
/// portamento.
#[derive(Clone)]
pub(crate) struct Phrasing {
    mode: Mode,
    glide: Control,
    /// Whether a note only slides if the one before is still held.
    only_tied: bool,
    /// For each note, when all that started before it are let go. All voices share them.
    held_until: Arc<OnceLock<Vec<Time>>>,
    seed: u64,
}

/// How many notes can play at once.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Mode {
    Poly,
    Choke,
    Mono,
}

/// The notes that one voice plays. There is only one, unless they are tied.
#[derive(Clone)]
pub(crate) struct Phrase {
    /// The notes, each with the time from which it is played. A note can come back.
    notes: Vec<(Time, Note)>,
    /// The place of the note that is played now.
    now: usize,
    /// When the last note is let go.
    pub(crate) end: Time,
    /// When another note stops the voice.
    cut: Option<Time>,
    /// There is none if no note ever slides.
    glide: Option<Control>,
    /// How many octaves away the slide started, and how much of the way is left.
    slide: f64,
    left: f64,
    velocity: Follower,
    seed: u64,
}

/// What a voice plays in one block.
pub(crate) struct PhraseBlock {
    /// When the block starts.
    pub(crate) start: Time,
    /// When the last note is let go.
    pub(crate) end: Time,
    pub(crate) hertz: [f64; BLOCK],
    pub(crate) velocities: [f64; BLOCK],
    /// A random number for each note, from -1 to 1.
    pub(crate) chances: [f64; BLOCK],
    /// How loud the voice still is while another note stops it.
    pub(crate) fades: [f64; BLOCK],
}

/// Stands in for a note that goes on in the voice of another.
pub(crate) struct Silent;

impl Voice for Silent {
    fn process(&mut self, _: Time, _: &mut [Frame]) {}
}

impl Phrasing {
    /// The seed is for the chance of each note.
    pub(crate) fn new(settings: &mut Settings<'_>, usual: Mode, seed: u64) -> Self {
        let mut modes = [
            ("poly", Mode::Poly),
            ("choke", Mode::Choke),
            ("mono", Mode::Mono),
        ];
        // The first one is the usual one.
        modes.sort_by_key(|(_, mode)| *mode != usual);
        Self {
            mode: settings.choice(
                "mode",
                "How many notes can play at once. `poly` lets any number ring over each other. In \
                 `choke`, each note starts the sound again and stops the ones before, as a closed \
                 hi-hat does with an open one. In `mono`, a note that starts while another is held \
                 is tied to it: the sound goes on and only its pitch changes, with the envelopes \
                 and the `gainDb` of the first. If it is let go before the other, the voice goes \
                 back to that one.",
                &modes,
            ),
            glide: settings.number(
                "glideSeconds",
                "How long a note takes to slide in from the pitch of the one before.",
                0.0,
                0.0..=10.0,
            ),
            only_tied: settings.choice(
                "glideMode",
                "Whether every note slides, or only one that starts while the one before is held.",
                &[("always", false), ("tied", true)],
            ),
            held_until: Arc::default(),
            seed,
        }
    }

    /// Whether a note goes on in the voice of an earlier one.
    fn is_tied(&self, notes: &[Note], index: usize) -> bool {
        let held_until = self.held_until.get_or_init(|| {
            let ends = notes.iter().scan(Time::MIN, |latest, note| {
                let before = *latest;
                *latest = before.max(note.end);
                Some(before)
            });
            ends.collect()
        });
        self.mode == Mode::Mono && held_until[index] > notes[index].start
    }

    /// The voice that a note starts, made from the notes that it plays.
    pub(crate) fn voice<T: Voice + 'static>(
        &self,
        notes: &[Note],
        index: usize,
        make: impl FnOnce(Phrase) -> T,
    ) -> Box<dyn Voice> {
        match self.phrase(notes, index) {
            Some(phrase) => Box::new(make(phrase)),
            None => Box::new(Silent),
        }
    }

    /// When the voice is over that a note starts, if nothing else ends it before `over`.
    pub(crate) fn end(
        &self,
        notes: &[Note],
        index: usize,
        over: impl FnOnce(&Phrase) -> Time,
    ) -> Time {
        let phrase = self.phrase(notes, index);
        phrase.map_or(notes[index].start, |phrase| phrase.cut(over(&phrase)))
    }

    /// The notes that are played by the voice that starts with a note, if there is one.
    pub(crate) fn phrase(&self, notes: &[Note], index: usize) -> Option<Phrase> {
        if self.is_tied(notes, index) {
            return None;
        }
        let next = (index + 1..notes.len()).find(|&next| !self.is_tied(notes, next));
        let tied = &notes[index..next.unwrap_or(notes.len())];
        let first = &notes[index];
        let before = notes[..index].iter().rfind(|note| note.start < first.start);
        let before = before.filter(|before| !self.only_tied || before.end > first.start);
        let slide = before.map(|before| {
            octaves(
                before.frequency.at(first.start),
                first.frequency.at(first.start),
            )
        });
        Some(Phrase {
            notes: changes(tied),
            now: 0,
            end: tied.iter().map(|note| note.end).max().unwrap_or(first.end),
            cut: match self.mode {
                Mode::Poly => None,
                Mode::Choke => next_start(notes, index),
                Mode::Mono => next.map(|next| notes[next].start),
            },
            glide: Some(self.glide.clone()),
            slide: slide.unwrap_or(0.0),
            left: 1.0,
            velocity: Follower::new([0.0, 1.0], TOUCH),
            seed: self.seed,
        })
    }
}

impl Phrase {
    /// A note that has nothing to do with any other.
    pub(crate) fn alone(note: &Note) -> Self {
        Self {
            notes: vec![(note.start, note.clone())],
            now: 0,
            end: note.end,
            cut: None,
            glide: None,
            slide: 0.0,
            left: 0.0,
            velocity: Follower::new([0.0, 1.0], TOUCH),
            seed: 0,
        }
    }

    /// When another note stops the voice, if one does.
    pub(crate) fn stop(&self) -> Option<Time> {
        self.cut
    }

    /// When the voice starts.
    pub(crate) fn start(&self) -> Time {
        self.notes[0].0
    }

    /// When the voice is over, if nothing else ends it before the time `over`.
    pub(crate) fn cut(&self, over: Time) -> Time {
        self.cut.map_or(over, |cut| over.min(cut + samples(CUT)))
    }

    /// The last note alone, for what is heard when it is let go.
    pub(crate) fn last(&self) -> Self {
        let mut last = self.clone();
        last.notes.drain(..self.notes.len() - 1);
        last.slide = 0.0;
        last
    }

    /// The note that the voice starts with.
    pub(crate) fn first_note(&self) -> &Note {
        &self.notes[0].1
    }

    /// The softest and the hardest velocity of the notes.
    pub(crate) fn velocities(&self) -> [f64; 2] {
        let velocities = self.notes.iter().map(|(_, note)| note.velocity);
        [
            velocities.clone().fold(1.0, f64::min),
            velocities.fold(0.0, f64::max),
        ]
    }

    /// Whether the pitch stays where it is.
    pub(crate) fn is_still(&self) -> bool {
        let range = self.notes[0].1.frequency.range();
        let longest = self.glide.as_ref().map(|glide| *glide.range().end());
        let glides = self.slide != 0.0 && longest > Some(0.0);
        self.notes.len() == 1 && range.start() >= range.end() && !glides
    }

    /// What is played in the block that starts at `start`, which goes on where the last one
    /// stopped.
    pub(crate) fn play(&mut self, start: Time) -> PhraseBlock {
        let glide = self.glide.as_ref().map(|glide| glide.values(start));
        let glide = glide.unwrap_or([0.0; BLOCK]);
        let mut note = &self.notes[self.now].1;
        let mut pitches = note.frequency.values(start);
        let mut chance = chance_of(note, self.seed);
        let mut block = PhraseBlock {
            start,
            end: self.end,
            hertz: [0.0; BLOCK],
            velocities: [0.0; BLOCK],
            chances: [0.0; BLOCK],
            fades: [1.0; BLOCK],
        };
        for (i, now) in (0..BLOCK).zip(start..) {
            while let Some((at, next)) = self.notes.get(self.now + 1)
                && *at <= now
            {
                let last = pitches[i];
                self.now += 1;
                note = next;
                pitches = note.frequency.values(start);
                chance = chance_of(note, self.seed);
                self.slide = self.slide * self.left + octaves(last, pitches[i]);
                self.left = 1.0;
            }
            // Without a glide this is 0 at once.
            self.left = (self.left - 1.0 / (glide[i] * f64::from(SAMPLE_RATE))).max(0.0);
            let away = self.slide * self.left;
            block.hertz[i] = if away == 0.0 {
                pitches[i]
            } else {
                pitches[i] * libm::exp2(away)
            };
            block.velocities[i] = note.velocity;
            block.chances[i] = chance;
            if let Some(cut) = self.cut {
                let left = f64::from(cut - now) / f64::from(samples(CUT)) + 1.0;
                // Half a wave of a cosine, which has no corners.
                let way = 1.0 - left.clamp(0.0, 1.0);
                block.fades[i] = f64::midpoint(1.0, libm::cos(PI * way));
            }
        }
        self.velocity.follow(&mut block.velocities);
        block
    }
}

/// When the next note starts that isn't played at the same time. The notes of a chord don't stop
/// each other.
pub(crate) fn next_start(notes: &[Note], index: usize) -> Option<Time> {
    let start = notes[index].start;
    let mut later = notes[index..].iter().map(|note| note.start);
    later.find(|later| *later > start)
}

/// The note that is played after each moment at which that changes. It is the last one that
/// started among those that are still held.
fn changes(notes: &[Note]) -> Vec<(Time, Note)> {
    let times: BTreeSet<_> = notes
        .iter()
        .flat_map(|note| [note.start, note.end])
        .collect();
    let mut changes: Vec<(Time, usize)> = Vec::new();
    for time in times {
        let held = notes
            .iter()
            .rposition(|note| (note.start..note.end).contains(&time));
        if let Some(held) = held
            && changes.last().is_none_or(|&(_, last)| last != held)
        {
            changes.push((time, held));
        }
    }
    let changes = changes.into_iter();
    changes
        .map(|(time, held)| (time, notes[held].clone()))
        .collect()
}

/// A random number from -1 to 1 that is always the same for the same note.
fn chance_of(note: &Note, seed: u64) -> f64 {
    Random::of(note, seed).split().next()
}
