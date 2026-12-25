//! Clapping hands.

use moonliner_engine::{Control, Frame, Note, Settings, Time};

use super::{DrumKind, DrumSound, Fall, Hiss, Hit, Pitch, per_hit};
use crate::{
    controls::{Dial, HIGHEST},
    dsp::{FAST_RATE, FLAT_Q, FilterShape, StateVariable, TIMES, slower},
};

/// How low the hands go, where 1 is the frequency that they are around.
const LOWEST: f64 = 0.7;

/// Noise around a frequency that starts anew for each hand.
///
/// The TR-808 plays three short bursts of noise and a longer one, about 11 ms apart. This is what
/// the public domain recordings of one by M. Fischer have. See also its [service
/// notes](https://www.manualslib.com/manual/1294765/Roland-Tr-808.html?page=6).
pub(crate) struct Clap {
    hands: Control,
    spread: Control,
    decay: Control,
    tone: Dial,
    q: Dial,
    width: Dial,
}

impl Clap {
    /// How many hands clap before the last one, and how many seconds they are apart.
    fn before(&self, start: Time) -> (f64, f64) {
        let hands = libm::round(self.hands.at(start));
        (hands - 1.0, self.spread.at(start))
    }
}

impl DrumKind for Clap {
    const NUMBER: u64 = 1;
    const LEVEL_DB: f64 = 0.0;
    const EDGE: f64 = 2000.0;
    const DULLNESS: f64 = 0.2;
    const DRIVE: f64 = 6.0;
    const AVERAGE: f64 = 0.3;
    const ABOUT_DRIVE: &str =
        "How hard the clap is driven. 6 makes it dense, and from 18 up it crunches.";
    const VARIATION: f64 = 0.1;

    fn new(settings: &mut Settings<'_>) -> Self {
        Self {
            hands: per_hit(
                settings,
                "hands",
                "How many hands clap one after the other, as a whole number. 1 is a single clap, \
                 4 the one of drum machines, and 8 a small crowd.",
                4.0,
                1.0..=12.0,
            ),
            spread: per_hit(
                settings,
                "spreadSeconds",
                "How long it is from one hand to the next. 0.005 is a tight smack, 0.011 usual, \
                 and from 0.02 up each hand is heard by itself.",
                0.011,
                0.002..=0.06,
            ),
            decay: per_hit(
                settings,
                "decaySeconds",
                "How long the last hand rings. 0.1 is dry, 0.3 usual, and 1 sounds like a hall.",
                0.3,
                0.02..=4.0,
            ),
            tone: Dial::ratio(
                settings,
                "toneHz",
                "What the hands sound like. 700 is hollow, 1200 usual, and 2500 a sharp snap.",
                1200.0,
                200.0..=8000.0,
            ),
            q: Dial::ratio(
                settings,
                "q",
                "How narrow the sound of the hands is. 0.5 is airy, and from 4 up it whistles like \
                 a tone.",
                1.2,
                0.1..=20.0,
            ),
            width: Dial::new(
                settings,
                "width",
                "How far the hands are apart from left to right. At 0 they are all in the middle.",
                0.3,
                0.0..=1.0,
            ),
        }
    }

    fn seconds(&self, note: &Note) -> f64 {
        let (hands, spread) = self.before(note.start);
        hands * spread + self.decay.at(note.start)
    }

    fn strike(&self, mut hit: Hit) -> impl DrumSound + 'static {
        let (hands, spread) = self.before(hit.start);
        let last = Fall::new(self.decay.at(hit.start), 1.0);
        ClapSound {
            hands,
            spread,
            until_next: spread * FAST_RATE,
            fall: if hands > 0.0 {
                Fall::new(spread, 1.0)
            } else {
                last.clone()
            },
            last,
            hertz: self.tone.clone(),
            q: self.q.clone(),
            width: self.width.clone(),
            hiss: Hiss::new(hit.random.split()),
            lows: StateVariable::new(),
            pitch: hit.pitch,
        }
    }
}

struct ClapSound {
    pitch: Pitch,
    /// How many hands are still to come before the last one, and how many seconds they are apart.
    hands: f64,
    spread: f64,
    /// How many samples it is until the next hand, at the higher rate.
    until_next: f64,
    fall: Fall,
    last: Fall,
    hertz: Dial,
    q: Dial,
    width: Dial,
    hiss: Hiss,
    /// Takes away the lows, which hands don't have.
    lows: StateVariable,
}

impl ClapSound {
    /// How loud the hands are in the next sample.
    fn level(&mut self) -> f64 {
        if self.hands > 0.0 && self.until_next < 1.0 {
            self.hands -= 1.0;
            self.until_next += self.spread * FAST_RATE;
            self.fall = if self.hands > 0.0 {
                Fall::new(self.spread, 1.0)
            } else {
                self.last.clone()
            };
        }
        self.until_next -= 1.0;
        self.fall.next()
    }
}

impl DrumSound for ClapSound {
    fn write(&mut self, start: Time, out: &mut [Frame]) {
        let (hertz, higher) = (self.hertz.values(start), self.pitch.times_higher(start));
        let (qs, widths) = (self.q.values(start), self.width.values(start));
        for (i, frames) in out.chunks_exact_mut(TIMES.into()).enumerate() {
            let hertz = (hertz[i] * higher[i]).min(HIGHEST);
            for frame in frames {
                let level = self.level();
                let hiss = self.hiss.next(hertz, qs[i], widths[i]);
                let lowest = slower(LOWEST * hertz);
                let hands = self
                    .lows
                    .process(hiss, FilterShape::HighPass, lowest, FLAT_Q);
                *frame = hands.map(|hand| hand * level);
            }
        }
    }
}
