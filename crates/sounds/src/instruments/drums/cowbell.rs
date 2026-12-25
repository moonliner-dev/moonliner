//! Cowbells.

use moonliner_engine::{Control, Frame, Note, Settings, Time};

use super::{DrumKind, DrumSound, Fall, Hit, Metal, Pitch, Square, per_hit};
use crate::{
    controls::{Dial, HIGHEST},
    dsp::{FilterShape, StateVariable, TIMES, slower},
};

/// How loud the lower of the two waves is next to the higher one.
const LOWER_LEVEL: f64 = 0.55;

/// How narrow the sound of the bell is.
const Q: f64 = 2.8;

/// How long the stick is heard in seconds.
const STRIKE: f64 = 0.08;

/// How loud the bell is in all.
const LOUDNESS: f64 = 0.75;

/// Two square waves that don't fit together, of which a filter leaves the middle, and which fall
/// quickly at first and slowly after that.
///
/// This is how the TR-808 does it. The pitches, the filter and the fall are those of the public
/// domain recording of one by M. Fischer. See K. J. Werner, J. S. Abel and J. O. Smith, [*More
/// cowbell: a physically-informed, circuit-bendable, digital model of the TR-808
/// cowbell*](https://ccrma.stanford.edu/papers/more-cowbell-physically-informed-circuit-bendable-digital-model-of-tr-808-cowbell).
pub(crate) struct Cowbell {
    tune: Dial,
    tone: Dial,
    strike_level: Dial,
    decay: Control,
}

impl DrumKind for Cowbell {
    const NUMBER: u64 = 2;
    const LEVEL_DB: f64 = -6.0;
    const EDGE: f64 = 2000.0;
    const DULLNESS: f64 = 0.5;
    const DRIVE: f64 = 3.0;
    const AVERAGE: f64 = 0.5;
    const ABOUT_DRIVE: &str = "How hard the bell is driven. 6 makes it fuller, and from 18 up it is \
         the distorted bell of phonk.";
    const VARIATION: f64 = 0.0;

    fn new(settings: &mut Settings<'_>) -> Self {
        Self {
            tune: Dial::ratio(
                settings,
                "tuneHz",
                "The pitch of the bell, which is the lower of its two tones. The usual one is an \
                 octave above the note, so that a melody is in tune. 540 is an 808, 400 a large \
                 bell, and 800 a small one.",
                523.251,
                100.0..=4000.0,
            ),
            tone: Dial::ratio(
                settings,
                "toneHz",
                "What the bell sounds like. 600 is dull and hollow, 850 usual, and 2500 thin and \
                 sharp.",
                850.0,
                200.0..=8000.0,
            ),
            strike_level: Dial::new(
                settings,
                "strikeLevel",
                "How much the stick stands out at the start. Little of it lets the bell sing like \
                 a lead, and much of it is short and dry.",
                0.8,
                0.0..=1.0,
            ),
            decay: per_hit(
                settings,
                "decaySeconds",
                "How long the bell rings. 0.2 is muted, 0.8 usual, and 2 rings through the bar.",
                0.8,
                0.02..=6.0,
            ),
        }
    }

    fn seconds(&self, note: &Note) -> f64 {
        self.decay.at(note.start)
    }

    fn strike(&self, mut hit: Hit) -> impl DrumSound + 'static {
        CowbellSound {
            waves: [Square::new(&mut hit.random), Square::new(&mut hit.random)],
            hertz: self.tune.clone(),
            tone: self.tone.clone(),
            filter: StateVariable::new(),
            strike_level: self.strike_level.clone(),
            stick: Fall::new(STRIKE.min(hit.seconds), 1.0),
            fall: Fall::new(hit.seconds, 1.0),
            pitch: hit.pitch,
        }
    }
}

struct CowbellSound {
    pitch: Pitch,
    waves: [Square; 2],
    hertz: Dial,
    tone: Dial,
    filter: StateVariable,
    strike_level: Dial,
    stick: Fall,
    fall: Fall,
}

impl DrumSound for CowbellSound {
    fn write(&mut self, start: Time, out: &mut [Frame]) {
        let (hertz, higher) = (self.hertz.values(start), self.pitch.times_higher(start));
        let (tones, strikes) = (self.tone.values(start), self.strike_level.values(start));
        for (i, frames) in out.chunks_exact_mut(TIMES.into()).enumerate() {
            let hertz = hertz[i] * higher[i];
            let tone = slower((tones[i] * higher[i]).min(HIGHEST));
            for frame in frames {
                let [low, high] = &mut self.waves;
                let waves = LOWER_LEVEL * low.next(hertz) + high.next(hertz * Metal::COWBELL);
                let bell = self
                    .filter
                    .process([waves; 2], FilterShape::BandPass, tone, Q);
                let stick = strikes[i] * self.stick.next();
                let level = LOUDNESS * (stick + (1.0 - strikes[i]) * self.fall.next());
                *frame = bell.map(|sample| sample * level);
            }
        }
    }
}
