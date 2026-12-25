//! What makes the tone.

use std::array::from_fn;

use moonliner_engine::{BLOCK, Frame, SAMPLE_RATE, Settings};

use super::{
    dial::RoutedDial,
    routing::{Source, Sources},
    tables::{SAW, SINE, SQUARE, TRIANGLE, Table},
    wavetable::{WavePosition, Wavetable},
};
use crate::{
    controls::{Dial, named},
    dsp::{Memo, Pan, Random, ratio},
};

/// Plays a row of waves.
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
    ratio: Memo<f64, f64>,
    sides: Pan,
    reader: Reader,
}

/// Where the knobs of an oscillator are in one block.
pub(super) struct OscillatorBlock {
    /// How much of a turn goes by in a sample that is heard.
    steps: [f64; BLOCK],
    places: [WavePosition; BLOCK],
    phases: [f64; BLOCK],
}

impl Oscillator {
    /// `part` is the name of the oscillator, and `level` is how loud it usually is.
    pub(super) fn new(settings: &mut Settings<'_>, part: &str, level: f64) -> Self {
        let (table, fixed_position) = table(settings, part);
        let is_random = settings.choice(
            &named(part, "Start"),
            "Where in the wave a note starts: at a random place, which is the same in every \
             render, or always at the same one.",
            &[("random", true), ("same", false)],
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
            ratio: Memo::new(),
            sides: Pan::new(),
            reader: Reader::default(),
        }
    }

    /// Gets ready for a note.
    pub(super) fn start(&mut self, random: &mut Random) {
        let mut random = random.split();
        if self.is_random {
            self.reader.turn = random.part();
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

    /// Adds its sound to `out`, in which there are `times` samples for each one that is heard.
    pub(super) fn add_to(
        &mut self,
        out: &mut [Frame],
        sources: &mut Sources<'_>,
        times: u8,
        block: &OscillatorBlock,
    ) {
        if self.level.is_off() {
            return;
        }
        let waves = self.table.waves();
        let levels = self.level.values(sources);
        let [left, right] = self.sides.sides(&self.pan.values(sources.phrase.start));
        let pace = 1.0 / f64::from(times);
        for (i, frames) in out.chunks_exact_mut(times.into()).enumerate() {
            let step = block.steps[i];
            for frame in frames {
                let height = self
                    .reader
                    .read(waves, step, block.phases[i], block.places[i]);
                self.reader.advance(step * pace);
                frame[0] += height * levels[i] * left[i];
                frame[1] += height * levels[i] * right[i];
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
struct Reader {
    /// How much of a turn is over.
    turn: f64,
    version: usize,
}

impl Reader {
    /// The height of the wave at a phase from here, which is less than a turn. `step` is how much
    /// of a turn goes by in a sample that is heard, which says how many overtones have room.
    fn read(&mut self, waves: &Wavetable, step: f64, phase: f64, place: WavePosition) -> f64 {
        waves.read(&mut self.version, wrapped(self.turn + phase), step, place)
    }

    fn advance(&mut self, step: f64) {
        self.turn = wrapped(self.turn + step);
    }
}

/// What is left of some turns without the last whole one.
fn wrapped(turns: f64) -> f64 {
    if turns < 1.0 { turns } else { turns.fract() }
}
