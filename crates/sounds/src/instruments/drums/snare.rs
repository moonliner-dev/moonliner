//! The snare drum.

use moonliner_engine::{Control, Frame, Note, Settings, Time};

use super::{Dive, DrumKind, DrumSound, Fall, Hiss, Hit, Pitch, Sine, per_hit};
use crate::{controls::Dial, dsp::TIMES};

/// How long the pitch takes to fall in seconds, which is over before anybody could follow it.
const DROP: f64 = 0.04;

/// How much higher the second tone of the drum is than the first, and how loud it is. This is what
/// the public domain recordings of a TR-808 by M. Fischer have.
const SECOND: f64 = 1.98;
const SECOND_LEVEL: f64 = 0.35;

/// What makes both tones together as loud as one.
const LOUDNESS: f64 = 1.0 / (1.0 + SECOND_LEVEL);

/// How narrow the noise of the wires is.
const Q: f64 = 0.6;

/// Two tones for the drum, and noise for the wires that rattle below it.
///
/// This is how the TR-808 and the TR-909 do it as well. See G. Reid, [*Practical snare drum
/// synthesis*](https://www.soundonsound.com/techniques/practical-snare-drum-synthesis).
pub(crate) struct Snare {
    tune: Dial,
    drop: Control,
    body_level: Dial,
    body_decay: Control,
    snap_level: Dial,
    snap_decay: Control,
    snap: Dial,
}

impl DrumKind for Snare {
    const NUMBER: u64 = 8;
    const LEVEL_DB: f64 = -1.0;
    const EDGE: f64 = 1000.0;
    const DULLNESS: f64 = 0.1;
    const DRIVE: f64 = 3.0;
    const AVERAGE: f64 = 0.4;
    const ABOUT_DRIVE: &str = "How hard the whole snare is driven. 6 glues the drum and the wires \
         together, and from 18 up it crunches.";
    const VARIATION: f64 = 0.1;

    fn new(settings: &mut Settings<'_>) -> Self {
        Self {
            tune: Dial::ratio(
                settings,
                "tuneHz",
                "The pitch of the drum itself. 140 is deep and fat, 190 usual, and 300 tight and \
                 high.",
                190.0,
                60.0..=1000.0,
            ),
            drop: per_hit(
                settings,
                "dropSemitones",
                "How far the pitch falls at the start. More of it punches harder, and from 24 up \
                 it sounds like a laser.",
                7.0,
                0.0..=48.0,
            ),
            body_level: Dial::new(
                settings,
                "bodyLevel",
                "How loud the drum itself is. Without it, only the hiss of the wires is left.",
                0.8,
                0.0..=1.0,
            ),
            body_decay: per_hit(
                settings,
                "bodyDecaySeconds",
                "How long the drum itself rings. 0.1 is a dry knock, and 0.4 an open drum.",
                0.18,
                0.01..=2.0,
            ),
            snap_level: Dial::new(
                settings,
                "snapLevel",
                "How loud the wires are that rattle below the drum. Without them, it is a tom.",
                0.8,
                0.0..=1.0,
            ),
            snap_decay: per_hit(
                settings,
                "snapDecaySeconds",
                "How long the wires rattle. 0.1 is tight, 0.3 usual, and 0.6 a big snare for \
                 slow songs.",
                0.3,
                0.01..=3.0,
            ),
            snap: Dial::ratio(
                settings,
                "snapHz",
                "What the wires sound like. 2000 is dark and papery, 5000 crisp, and 9000 thin \
                 and sharp.",
                4500.0,
                500.0..=14_000.0,
            ),
        }
    }

    fn seconds(&self, note: &Note) -> f64 {
        let seconds = [&self.body_decay, &self.snap_decay].map(|knob| knob.at(note.start));
        seconds[0].max(seconds[1])
    }

    fn strike(&self, mut hit: Hit) -> impl DrumSound + 'static {
        SnareSound {
            hertz: self.tune.clone(),
            dive: Dive::new(self.drop.at(hit.start), DROP, 1.0),
            waves: [Sine::new(), Sine::new()],
            body_level: self.body_level.clone(),
            body: Fall::new(self.body_decay.at(hit.start), 1.0),
            snap_level: self.snap_level.clone(),
            snap: Fall::new(self.snap_decay.at(hit.start), 1.0),
            snap_hertz: self.snap.clone(),
            hiss: Hiss::new(hit.random.split()),
            pitch: hit.pitch,
        }
    }
}

struct SnareSound {
    pitch: Pitch,
    hertz: Dial,
    dive: Dive,
    waves: [Sine; 2],
    body_level: Dial,
    body: Fall,
    snap_level: Dial,
    snap: Fall,
    snap_hertz: Dial,
    hiss: Hiss,
}

impl DrumSound for SnareSound {
    fn write(&mut self, start: Time, out: &mut [Frame]) {
        let (hertz, higher) = (self.hertz.values(start), self.pitch.times_higher(start));
        let body_levels = self.body_level.values(start);
        let snap_levels = self.snap_level.values(start);
        let snap_hertz = self.snap_hertz.values(start);
        for (i, frames) in out.chunks_exact_mut(TIMES.into()).enumerate() {
            for frame in frames {
                let hertz = hertz[i] * higher[i] * self.dive.next();
                let [first, second] = &mut self.waves;
                let tones = first.next(hertz) + SECOND_LEVEL * second.next(SECOND * hertz);
                let body = LOUDNESS * tones * self.body.next() * body_levels[i];
                let snap = self.snap.next() * snap_levels[i];
                let hiss = self.hiss.next(snap_hertz[i], Q, 0.0);
                *frame = hiss.map(|hiss| body + hiss * snap);
            }
        }
    }
}
