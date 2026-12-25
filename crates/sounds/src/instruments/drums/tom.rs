//! Toms, and all other drums without wires or a pedal.

use moonliner_engine::{Control, Frame, Note, Settings, Time};

use super::{
    Dive, DrumKind, DrumSound, Fall, Hit, Pitch, Sine,
    click::{Click, ClickKnobs},
    per_hit,
};
use crate::{controls::Dial, dsp::TIMES};

/// How much higher the other tones of a round skin are than its lowest one, and how loud they are.
/// See R. Nave, [*Circular membrane
/// modes*](https://hyperphysics.gsu.edu/hbase/Music/cirmem.html).
const OVERTONES: [(f64, f64); 3] = [(1.593, 0.7), (2.135, 0.5), (2.295, 0.4)];

/// A round skin that is struck with a stick, whose pitch falls a little.
///
/// The toms and the congas of the TR-808 have only the lowest tone. The others make it sound like
/// a real drum, and are over sooner because they move faster.
pub(crate) struct Tom {
    drop: Control,
    drop_seconds: Control,
    decay: Control,
    overtones: Dial,
    click: ClickKnobs,
}

impl DrumKind for Tom {
    const NUMBER: u64 = 9;
    const LEVEL_DB: f64 = 0.0;
    const EDGE: f64 = 1000.0;
    const DULLNESS: f64 = 1.0;
    const DRIVE: f64 = 3.0;
    const AVERAGE: f64 = 1.0;
    const ABOUT_DRIVE: &str =
        "How hard the drum is driven. 6 makes it fuller, and from 18 up it growls.";
    const VARIATION: f64 = 0.1;

    fn new(settings: &mut Settings<'_>) -> Self {
        Self {
            drop: per_hit(
                settings,
                "dropSemitones",
                "How far above the note the drum starts before its pitch falls. 2 is an 808 or a \
                 conga, 5 a tom that is hit hard, and from 12 up it sounds like the electronic \
                 drums of the eighties.",
                4.0,
                0.0..=48.0,
            ),
            drop_seconds: per_hit(
                settings,
                "dropSeconds",
                "How long the pitch takes to fall to the note. 0.05 only adds a knock, and from \
                 0.2 up the fall can be heard as a slide.",
                0.1,
                0.002..=2.0,
            ),
            decay: per_hit(
                settings,
                "decaySeconds",
                "How long the drum rings. 0.3 is a conga or a damped tom, 0.8 usual, and 2 an open \
                 floor tom.",
                0.8,
                0.02..=6.0,
            ),
            overtones: Dial::new(
                settings,
                "overtones",
                "How much of the skin is heard next to the note. At 0 it is as pure as an 808, 0.3 \
                 sounds like a real drum, and 1 hollow like a barrel. More of it leaves less of the \
                 note, which is a little quieter.",
                0.3,
                0.0..=1.0,
            ),
            click: ClickKnobs::new(settings, 0.5, 2500.0),
        }
    }

    fn seconds(&self, note: &Note) -> f64 {
        self.decay.at(note.start)
    }

    fn strike(&self, mut hit: Hit) -> impl DrumSound + 'static {
        TomSound {
            dive: Dive::new(
                self.drop.at(hit.start),
                self.drop_seconds.at(hit.start),
                1.0,
            ),
            lowest: (Sine::new(), Fall::new(hit.seconds, 1.0)),
            others: OVERTONES.map(|(higher, _)| {
                let fall = Fall::new(hit.seconds / higher, 1.0);
                (Sine::new(), fall)
            }),
            overtones: self.overtones.clone(),
            click: self.click.start(&mut hit),
            pitch: hit.pitch,
        }
    }
}

struct TomSound {
    pitch: Pitch,
    dive: Dive,
    lowest: (Sine, Fall),
    others: [(Sine, Fall); 3],
    overtones: Dial,
    click: Click,
}

impl DrumSound for TomSound {
    fn write(&mut self, start: Time, out: &mut [Frame]) {
        let (hertz, overtones) = (self.pitch.hertz(start), self.overtones.values(start));
        for (i, frames) in out.chunks_exact_mut(TIMES.into()).enumerate() {
            for frame in frames {
                let hertz = hertz[i] * self.dive.next();
                let (wave, fall) = &mut self.lowest;
                let mut skin = wave.next(hertz) * fall.next();
                for ((wave, fall), (higher, level)) in self.others.iter_mut().zip(OVERTONES) {
                    skin += wave.next(hertz * higher) * fall.next() * level * overtones[i];
                }
                // The more of the skin is heard, the less of the note. The drum is then as loud.
                skin /= 1.0 + overtones[i];
                *frame = [skin; 2];
            }
        }
        self.click.add_to(start, out);
    }
}
