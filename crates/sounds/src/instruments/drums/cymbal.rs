//! Large cymbals.

use moonliner_engine::{Control, Frame, Note, Settings, Time};

use super::{DrumKind, DrumSound, Fall, Hit, Pitch, Shimmer, ShimmerKnobs, per_hit};
use crate::{
    controls::{Dial, HIGHEST},
    dsp::{FilterShape, StateVariable, TIMES, slower},
};

/// How loud the cymbal is by itself. This leaves room for the stick and the bell.
const LOUDNESS: f64 = 0.6;

/// How long the stick is heard in seconds, and how much louder than the rest it can be.
const STRIKE: f64 = 0.25;
const STRIKE_LEVEL: f64 = 1.5;

/// How narrow the bell is, and how much louder it is made because of that.
const BELL_Q: f64 = 5.0;
const BELL_LEVEL: f64 = 1.5;

/// Metal and noise that ring for long, with a stick at the start and a bell that is heard through
/// them.
///
/// The TR-808 also sends its metal through several filters that fade by themselves. See G. Reid,
/// [*Practical cymbal
/// synthesis*](https://www.soundonsound.com/techniques/practical-cymbal-synthesis).
pub(crate) struct Cymbal {
    shimmer: ShimmerKnobs,
    decay: Control,
    strike_level: Dial,
    bell_level: Dial,
    bell: Dial,
    width: Dial,
}

impl DrumKind for Cymbal {
    const NUMBER: u64 = 3;
    const LEVEL_DB: f64 = -6.0;
    const EDGE: f64 = 5000.0;
    const DULLNESS: f64 = 0.1;
    const DRIVE: f64 = 3.0;
    const AVERAGE: f64 = 0.3;
    const ABOUT_DRIVE: &str =
        "How hard the cymbal is driven. More of it is louder, denser and rougher.";
    const VARIATION: f64 = 0.1;

    fn new(settings: &mut Settings<'_>) -> Self {
        Self {
            shimmer: ShimmerKnobs::new(settings, 0.6, 2000.0, false),
            decay: per_hit(
                settings,
                "decaySeconds",
                "How long the cymbal rings. 1.5 is a splash, 5 a crash, and 8 a large one at the \
                 start of a chorus.",
                5.0,
                0.05..=15.0,
            ),
            strike_level: Dial::new(
                settings,
                "strikeLevel",
                "How much the stick stands out at the start. Little of it lets the cymbal come in \
                 softly, and much of it cuts through the mix.",
                0.25,
                0.0..=1.0,
            ),
            bell_level: Dial::new(
                settings,
                "bellLevel",
                "How loud the bell in the middle of the cymbal is. At 0 it is a crash, and from \
                 0.5 up a ride with a clear ping.",
                0.0,
                0.0..=1.0,
            ),
            bell: Dial::ratio(
                settings,
                "bellHz",
                "The pitch of the bell. 2000 is a heavy ride, and 5000 a small one.",
                3300.0,
                300.0..=12_000.0,
            ),
            width: Dial::new(
                settings,
                "width",
                "How far the cymbal spreads from left to right. At 0 it is in the middle.",
                0.4,
                0.0..=1.0,
            ),
        }
    }

    fn seconds(&self, note: &Note) -> f64 {
        self.decay.at(note.start)
    }

    fn strike(&self, mut hit: Hit) -> impl DrumSound + 'static {
        CymbalSound {
            shimmer: self.shimmer.start(&mut hit),
            fall: Fall::new(hit.seconds, 1.0),
            stick: Fall::new(STRIKE.min(hit.seconds), 1.0),
            strike_level: self.strike_level.clone(),
            bell_level: self.bell_level.clone(),
            bell_hertz: self.bell.clone(),
            bell: StateVariable::new(),
            width: self.width.clone(),
            pitch: hit.pitch,
        }
    }
}

struct CymbalSound {
    pitch: Pitch,
    shimmer: Shimmer,
    fall: Fall,
    stick: Fall,
    strike_level: Dial,
    bell_level: Dial,
    bell_hertz: Dial,
    bell: StateVariable,
    width: Dial,
}

impl DrumSound for CymbalSound {
    fn write(&mut self, start: Time, out: &mut [Frame]) {
        let higher = self.pitch.times_higher(start);
        let shimmers = self.shimmer.values(start, &higher);
        let strikes = self.strike_level.values(start);
        let (bells, bell_levels) = (self.bell_hertz.values(start), self.bell_level.values(start));
        let widths = self.width.values(start);
        for (i, frames) in out.chunks_exact_mut(TIMES.into()).enumerate() {
            let bell_hertz = slower((bells[i] * higher[i]).min(HIGHEST));
            for frame in frames {
                let metal = self.shimmer.metal(shimmers[i].hertz, widths[i]);
                let shimmer = self.shimmer.next(metal, shimmers[i], widths[i]);
                let bell = self
                    .bell
                    .process(metal, FilterShape::BandPass, bell_hertz, BELL_Q);
                let stick = 1.0 + STRIKE_LEVEL * strikes[i] * self.stick.next();
                let level = LOUDNESS * self.fall.next();
                *frame = [0, 1].map(|side| {
                    let bell = bell[side] * BELL_LEVEL * bell_levels[i];
                    (shimmer[side] * stick + bell) * level
                });
            }
        }
    }
}
