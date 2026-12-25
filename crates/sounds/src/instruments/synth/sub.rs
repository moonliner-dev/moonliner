//! A plain tone far below the others.

use moonliner_engine::{BLOCK, Frame, SAMPLE_RATE, Settings};

use super::{
    dial::RoutedDial,
    oscillator::Reader,
    routing::{Source, Sources},
    tables::{SAW, SINE, SQUARE, TRIANGLE, Table},
};
use crate::{
    controls::Dial,
    dsp::{Memo, ratio},
};

/// Gives a sound more weight. It always starts at the same place, and stays in the middle.
#[derive(Clone)]
pub(super) struct Sub {
    level: RoutedDial,
    semitones: Dial,
    /// Where its wave is among the classic shapes.
    position: f64,
    /// Whether it goes around the filters.
    is_direct: bool,
    ratio: Memo<f64, f64>,
    reader: Reader,
}

impl Sub {
    pub(super) fn new(settings: &mut Settings<'_>) -> Self {
        Self {
            level: RoutedDial::plain(
                settings,
                &Source::VELOCITY_AND_FREE,
                "subLevel",
                "How loud the sub is.",
                0.0,
                0.0..=1.0,
            ),
            semitones: Dial::new(
                settings,
                "subSemitones",
                "How far the sub is below the note. -12 is an octave. Only used if there is a sub.",
                -12.0,
                -48.0..=0.0,
            ),
            position: settings.choice(
                "subShape",
                "The wave of the sub.",
                &[
                    ("sine", SINE),
                    ("triangle", TRIANGLE),
                    ("saw", SAW),
                    ("square", SQUARE),
                ],
            ),
            is_direct: settings.choice(
                "subRouting",
                "Whether the sub goes through the filters, or around them, which keeps the bass \
                 firm however the filters move.",
                &[("filters", false), ("direct", true)],
            ),
            ratio: Memo::new(),
            reader: Reader::default(),
        }
    }

    pub(super) fn is_direct(&self) -> bool {
        self.is_direct
    }

    /// Adds its sound to `out`, in which there are `times` samples for each one that is heard.
    /// `hertz` is the pitch of the note.
    pub(super) fn add_to(
        &mut self,
        out: &mut [Frame],
        sources: &mut Sources<'_>,
        times: u8,
        hertz: &[f64; BLOCK],
    ) {
        if self.level.is_off() {
            return;
        }
        let waves = Table::Shapes.waves();
        let place = waves.place(self.position);
        let semitones = self.semitones.values(sources.phrase.start);
        let levels = self.level.values(sources);
        for (i, frames) in out.chunks_exact_mut(times.into()).enumerate() {
            let hertz = hertz[i] * self.ratio.get(semitones[i], ratio);
            let step = hertz / f64::from(SAMPLE_RATE);
            for frame in frames {
                let height = self.reader.read(waves, step, 0.0, place) * levels[i];
                self.reader.advance(step / f64::from(times));
                *frame = frame.map(|sample| sample + height);
            }
        }
    }
}
