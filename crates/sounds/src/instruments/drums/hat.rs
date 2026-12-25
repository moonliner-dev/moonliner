//! The hi-hat.

use moonliner_engine::{Control, Frame, Note, SAMPLE_RATE, Settings, Time};

use super::{DrumKind, DrumSound, Fall, Hit, Pitch, Shimmer, ShimmerKnobs, per_hit};
use crate::{
    controls::{Phrase, next_start},
    dsp::TIMES,
};

/// How much louder a hat is made than its noise and its metal are by themselves.
const LOUDNESS: f64 = 1.2;

/// Two small cymbals that are open or closed.
///
/// The TR-808 and the TR-909 have a knob for how long the open one rings, and any other hit stops
/// it. See G. Reid, [*Practical cymbal
/// synthesis*](https://www.soundonsound.com/techniques/practical-cymbal-synthesis).
pub(crate) struct Hat {
    shimmer: ShimmerKnobs,
    closed_decay: Control,
    open_decay: Control,
    /// How long a note has to be in seconds to open the hat.
    open: Control,
}

impl DrumKind for Hat {
    const NUMBER: u64 = 4;
    const LEVEL_DB: f64 = -11.0;
    const EDGE: f64 = 7000.0;
    const DULLNESS: f64 = 0.1;
    const DRIVE: f64 = 6.0;
    const AVERAGE: f64 = 0.3;
    const ABOUT_DRIVE: &str = "How hard the hat is driven. More of it is denser and rougher.";
    const VARIATION: f64 = 0.25;

    fn new(settings: &mut Settings<'_>) -> Self {
        Self {
            shimmer: ShimmerKnobs::new(settings, 0.4, 7000.0, true),
            closed_decay: per_hit(
                settings,
                "closedDecaySeconds",
                "How long a closed hat rings. 0.05 is a tick, 0.12 usual, and 0.25 loose.",
                0.12,
                0.01..=1.0,
            ),
            open_decay: per_hit(
                settings,
                "openDecaySeconds",
                "How long an open hat rings. 0.3 is short and tight, and 1 washes over the beat. \
                 The next note always stops it.",
                0.7,
                0.05..=5.0,
            ),
            open: settings.ticks(
                "openTicks",
                "How long a note has to be to open the hat, where 960 is a quarter note. A quarter \
                 note or a longer one usually opens it, and shorter ones play it closed. Each hit keeps the value that it starts with.",
                960.0,
                1.0..=3840.0,
            ),
        }
    }

    fn seconds(&self, note: &Note) -> f64 {
        // A note can be a sample shorter than its ticks, because it starts and ends on whole ones.
        let length = f64::from(note.end - note.start + 1) / f64::from(SAMPLE_RATE);
        let is_open = length >= self.open.at(note.start);
        let seconds = if is_open {
            &self.open_decay
        } else {
            &self.closed_decay
        };
        seconds.at(note.start)
    }

    fn stop(&self, _phrase: &Phrase, notes: &[Note], index: usize) -> Option<Time> {
        next_start(notes, index)
    }

    fn strike(&self, mut hit: Hit) -> impl DrumSound + 'static {
        HatSound {
            shimmer: self.shimmer.start(&mut hit),
            fall: Fall::new(hit.seconds, 1.0),
            pitch: hit.pitch,
        }
    }
}

struct HatSound {
    pitch: Pitch,
    shimmer: Shimmer,
    fall: Fall,
}

impl DrumSound for HatSound {
    fn write(&mut self, start: Time, out: &mut [Frame]) {
        let shimmers = self.shimmer.values(start, &self.pitch.times_higher(start));
        for (i, frames) in out.chunks_exact_mut(TIMES.into()).enumerate() {
            for frame in frames {
                let metal = self.shimmer.metal(shimmers[i].hertz, 0.0);
                let shimmer = self.shimmer.next(metal, shimmers[i], 0.0);
                let level = LOUDNESS * self.fall.next();
                *frame = shimmer.map(|sample| sample * level);
            }
        }
    }
}
