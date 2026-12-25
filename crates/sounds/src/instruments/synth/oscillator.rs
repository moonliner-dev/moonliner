//! What makes the tone.

use std::{array::from_fn, f64::consts::LN_2};

use moonliner_engine::{BLOCK, Frame, SAMPLE_RATE, Settings};

use super::{
    dial::RoutedDial,
    modulator::Modulator,
    routing::{Source, Sources},
    tables::{SAW, SINE, SQUARE, TRIANGLE, Table},
    wavetable::{WavePosition, Wavetable},
};
use crate::{
    controls::{Dial, named},
    dsp::{Memo, Pan, Random, ratio, whole},
};

/// Plays a row of waves with one or more voices, which are a little out of tune with each other.
#[derive(Clone)]
pub(super) struct Oscillator {
    table: Table,
    /// Where it always is in the table, if only one of the waves is wanted.
    fixed_position: Option<f64>,
    is_random: bool,
    position: RoutedDial,
    level: RoutedDial,
    semitones: RoutedDial,
    pan: Dial,
    phase: Dial,
    detune: RoutedDial,
    width: Dial,
    ratio: Memo<f64, f64>,
    voices: Vec<UnisonVoice>,
    /// What other oscillators hear, which is one voice that is in tune.
    middle: Reader,
}

/// One of the voices of an oscillator.
#[derive(Clone)]
struct UnisonVoice {
    reader: Reader,
    /// From the lowest voice at -1 to the highest at 1.
    height: f64,
    /// Where it is if the voices are as wide as they can be, from the left at -1 to the right at 1.
    side: f64,
    pan: Pan,
    /// The sample that comes out next while the voice is synced. It has to wait for the one after
    /// it.
    late: f64,
}

/// Where the knobs of an oscillator are in one block.
pub(super) struct OscillatorBlock {
    /// How much of a turn goes by in a sample that is heard.
    pub(super) steps: [f64; BLOCK],
    pub(super) places: [WavePosition; BLOCK],
    pub(super) phases: [f64; BLOCK],
}

impl Oscillator {
    /// `part` is the name of the oscillator, and `level` is how loud it usually is.
    pub(super) fn new(settings: &mut Settings<'_>, part: &str, level: f64) -> Self {
        let (table, fixed_position) = table(settings, part);
        let is_random = settings.choice(
            &named(part, "Start"),
            "Where in the wave a note starts: at a random place, which is the same in every \
             render, or always at the same one. Many voices that start the same are louder at \
             first, like a hit.",
            &[("random", true), ("same", false)],
        );
        let count = settings.fixed(
            &named(part, "Unison"),
            &format!("How many voices oscillator {part} has. All together are as loud as one."),
            1.0,
            1.0..=16.0,
        );
        let pan = Dial::new(
            settings,
            &named(part, "Pan"),
            &format!("Where oscillator {part} is, from the left at -1 to the right at 1."),
            0.0,
            -1.0..=1.0,
        );
        let phase = Dial::new(
            settings,
            &named(part, "Phase"),
            &format!(
                "How far into the wave oscillator {part} is, where 1 is a whole turn. This is on \
                 top of a random start."
            ),
            0.0,
            0.0..=1.0,
        );
        let width = Dial::new(
            settings,
            &named(part, "Width"),
            &format!(
                "How far the voices are spread between the left and the right. At 0 they are all \
                 in the middle. Needs an `{part}Unison` of more than 1."
            ),
            0.5,
            0.0..=1.0,
        );
        let mut dial = |sources, name, about: &str, usual, range| {
            RoutedDial::plain(settings, sources, &named(part, name), about, usual, range)
        };
        Self {
            table,
            fixed_position,
            is_random,
            position: dial(
                &Source::ALL,
                "Position",
                &format!(
                    "Where oscillator {part} is in its table, from the first wave at 0 to the last \
                     at 1. Between two waves it is a mix of both. Does nothing if `{part}Table` is \
                     a single wave."
                ),
                0.0,
                0.0..=1.0,
            ),
            level: dial(
                &Source::ALL,
                "Level",
                &format!("How loud oscillator {part} is."),
                level,
                0.0..=1.0,
            ),
            semitones: dial(
                &Source::NOT_VELOCITY,
                "Semitones",
                &format!("How far oscillator {part} is above the note. Fractions tune it finely."),
                0.0,
                -48.0..=48.0,
            ),
            pan,
            phase,
            detune: dial(
                &Source::FREE,
                "DetuneCents",
                &format!(
                    "How far the outer voices are out of tune. The others are evenly between \
                     them. Needs an `{part}Unison` of more than 1."
                ),
                12.0,
                0.0..=100.0,
            ),
            width,
            ratio: Memo::new(),
            voices: voices(whole(libm::round(count))),
            middle: Reader::default(),
        }
    }

    /// Gets ready for a note. If one oscillator changes another, where they start next to each
    /// other changes the tone. A single voice then always starts at the same place, so that every
    /// note sounds the same. Many voices drift through all places anyway.
    pub(super) fn start(&mut self, random: &mut Random, is_modulated: bool) {
        let mut random = random.split();
        if self.is_random && !(is_modulated && self.voices.len() == 1) {
            for voice in &mut self.voices {
                voice.reader.turn = random.part();
            }
        }
    }

    /// Turns the knobs that say which part of which wave is read. `hertz` is the pitch of the
    /// note.
    pub(super) fn settle(
        &mut self,
        sources: &mut Sources<'_>,
        hertz: &[f64; BLOCK],
    ) -> OscillatorBlock {
        let waves = self.table.waves();
        let semitones = self.semitones.values(sources);
        OscillatorBlock {
            steps: from_fn(|i| {
                hertz[i] * self.ratio.get(semitones[i], ratio) / f64::from(SAMPLE_RATE)
            }),
            places: if let Some(position) = self.fixed_position {
                [waves.place(position); BLOCK]
            } else {
                let positions = self.position.values(sources);
                positions.map(|position| waves.place(position))
            },
            phases: self.phase.values(sources.phrase.start),
        }
    }

    /// The waves, and what reads them for other oscillators.
    pub(super) fn middle(&mut self) -> (&Wavetable, &mut Reader) {
        (self.table.waves(), &mut self.middle)
    }

    /// Adds the sound of all voices to `out`, in which there are `times` samples for each one
    /// that is heard. The modulator bends their waves, if there is one.
    pub(super) fn add_to(
        &mut self,
        out: &mut [Frame],
        sources: &mut Sources<'_>,
        times: u8,
        block: &OscillatorBlock,
        modulator: Option<&Modulator>,
    ) {
        if self.level.is_off() {
            return;
        }
        let waves = self.table.waves();
        let start = sources.phrase.start;
        let (pans, widths) = (self.pan.values(start), self.width.values(start));
        let (levels, detunes) = (self.level.values(sources), self.detune.values(sources));
        #[expect(clippy::cast_precision_loss, reason = "there are few voices")]
        let count = self.voices.len() as f64;
        // Voices that are out of tune with each other add up by their power. Those that are synced
        // start again together all the time, and add up as they are.
        let is_together = modulator.is_some_and(Modulator::has_sync);
        let share = if is_together {
            1.0 / count
        } else {
            1.0 / count.sqrt()
        };
        let pace = 1.0 / f64::from(times);
        for voice in &mut self.voices {
            let places = from_fn(|i| (pans[i] + widths[i] * voice.side).clamp(-1.0, 1.0));
            let [left, right] = voice.pan.sides(&places);
            for (i, frames) in out.chunks_exact_mut(times.into()).enumerate() {
                let step = block.steps[i] * detuned(detunes[i] * voice.height);
                let level = levels[i] * share;
                for (j, frame) in frames.iter_mut().enumerate() {
                    let reader = &mut voice.reader;
                    let height = match modulator {
                        None => reader.read(waves, step, block.phases[i], block.places[i]),
                        Some(modulator) => {
                            let sample = i * usize::from(times) + j;
                            modulator.modulate(reader, &mut voice.late, waves, block, step, sample)
                        }
                    };
                    reader.advance(step * pace);
                    frame[0] += height * level * left[i];
                    frame[1] += height * level * right[i];
                }
            }
        }
    }
}

/// Reads which waves an oscillator plays, and where it always is among them, if only one is wanted.
fn table(settings: &mut Settings<'_>, part: &str) -> (Table, Option<f64>) {
    settings.choice(
        &named(part, "Table"),
        &format!(
            "The waves of oscillator {part}. `sine`, `triangle`, `saw` and `square` are one \
             wave each. In the others, `{part}Position` goes from wave to wave. `shapes`: a \
             sine at 0, a triangle at 0.333, a saw at 0.667 and a square at 1. `pulse`: up \
             for 50% of the time at 0, like a square, and for 5% at 1. This is the choice for \
             8-bit music, whose thin pulses are at 0.556 (25%) and 0.833 (12.5%). `vowels`: a, \
             e, i, o and u, every 0.25. `bells`: from soft to bright. `organ`: one drawbar \
             after the other. `digital`: a sine in fewer and fewer steps, which gets gritty."
        ),
        &[
            ("shapes", (Table::Shapes, None)),
            ("sine", (Table::Shapes, Some(SINE))),
            ("triangle", (Table::Shapes, Some(TRIANGLE))),
            ("saw", (Table::Shapes, Some(SAW))),
            ("square", (Table::Shapes, Some(SQUARE))),
            ("pulse", (Table::Pulse, None)),
            ("vowels", (Table::Vowels, None)),
            ("bells", (Table::Bells, None)),
            ("organ", (Table::Organ, None)),
            ("digital", (Table::Digital, None)),
        ],
    )
}

/// Reads one wave at its own pace.
#[derive(Clone, Default)]
pub(super) struct Reader {
    /// How much of a turn is over.
    pub(super) turn: f64,
    version: usize,
}

impl Reader {
    /// The height of the wave at a phase from here, which is less than a turn. `step` is how much
    /// of a turn goes by in a sample that is heard, which says how many overtones have room.
    pub(super) fn read(
        &mut self,
        waves: &Wavetable,
        step: f64,
        phase: f64,
        place: WavePosition,
    ) -> f64 {
        waves.read(&mut self.version, wrapped(self.turn + phase), step, place)
    }

    pub(super) fn advance(&mut self, step: f64) {
        self.turn = wrapped(self.turn + step);
    }
}

/// Spreads voices evenly. If one is on the left, the one that is as far from the middle but on
/// the other side of the note is on the right.
fn voices(count: usize) -> Vec<UnisonVoice> {
    let voices = (0..count).map(|number| {
        #[expect(clippy::cast_precision_loss, reason = "there are few voices")]
        let height = match count {
            1 => 0.0,
            _ => 2.0 * number as f64 / (count - 1) as f64 - 1.0,
        };
        let from_outside = number.min(count - 1 - number);
        UnisonVoice {
            reader: Reader::default(),
            height,
            side: if from_outside % 2 == 0 {
                height
            } else {
                -height
            },
            pan: Pan::new(),
            late: 0.0,
        }
    });
    voices.collect()
}

/// What is left of some turns without the last whole one.
fn wrapped(turns: f64) -> f64 {
    if turns < 1.0 { turns } else { turns.fract() }
}

/// How many times higher a pitch is after some cents.
///
/// These are the first terms of the series of the exponential function. For a semitone or less,
/// they are right to 10 digits, and much faster than the function itself.
fn detuned(cents: f64) -> f64 {
    const TERMS: [f64; 6] = [1.0 / 120.0, 1.0 / 24.0, 1.0 / 6.0, 0.5, 1.0, 1.0];
    const OCTAVE: f64 = LN_2 / 1200.0;
    TERMS
        .iter()
        .fold(0.0, |sum, term| sum * (cents * OCTAVE) + term)
}
