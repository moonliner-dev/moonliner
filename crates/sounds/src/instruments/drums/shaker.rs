//! Shakers and tambourines.

use moonliner_engine::{Control, Frame, Note, Settings, Time};

use super::{DrumKind, DrumSound, Fall, Hiss, Hit, Metal, Pitch, per_hit};
use crate::{
    controls::{Dial, HIGHEST},
    dsp::{FAST_RATE, FilterShape, Random, StateVariable, TIMES, slower},
};

/// How narrow the sound of a bead is.
const Q: f64 = 1.2;

/// How long each bead is heard in seconds.
const BEAD: f64 = 0.0007;

/// How loud the whole shaker is.
const LOUDNESS: f64 = 1.05;

/// The pitch of the lowest jingle in hertz, and how loud all of them are on average.
const JINGLES: f64 = 1900.0;
const JINGLE_LEVEL: f64 = 0.22;

/// Beads that fall on a shell one by one, at random.
///
/// This follows P. R. Cook, [*Physically informed sonic modeling
/// (PhISM)*](https://caml.music.mcgill.ca/~gary/618/week12/phism.html): each bead adds some energy
/// to a noise that dies away at once, and what is heard is the noise around the pitch of the shell.
pub(crate) struct Shaker {
    tone: Dial,
    beads: Dial,
    swell: Control,
    decay: Control,
    jingles: Dial,
    width: Dial,
}

impl DrumKind for Shaker {
    const NUMBER: u64 = 7;
    const LEVEL_DB: f64 = -11.0;
    const EDGE: f64 = 6000.0;
    const DULLNESS: f64 = 0.2;
    const DRIVE: f64 = 6.0;
    const AVERAGE: f64 = 0.3;
    const ABOUT_DRIVE: &str = "How hard the shaker is driven. More of it is denser and rougher.";
    const VARIATION: f64 = 0.3;

    fn new(settings: &mut Settings<'_>) -> Self {
        Self {
            tone: Dial::ratio(
                settings,
                "toneHz",
                "What the beads sound like. 3000 is a cabasa or a wooden shaker, 8000 usual, and \
                 12000 fine sand.",
                8000.0,
                500.0..=16_000.0,
            ),
            beads: Dial::ratio(
                settings,
                "beadsPerSecond",
                "How many beads fall. 100 rattles like a few dry peas, 3000 is usual, and from \
                 8000 up it is a smooth hiss.",
                3000.0,
                20.0..=20_000.0,
            ),
            swell: per_hit(
                settings,
                "swellSeconds",
                "How long the beads take to get to the other side. 0 is a hard shake that is right \
                 on time, and 0.05 a lazy one that is loudest a little later.",
                0.0,
                0.0..=0.5,
            ),
            decay: per_hit(
                settings,
                "decaySeconds",
                "How long it then takes to fade. 0.06 is a tight maraca, 0.12 usual, and 0.5 a \
                 tambourine that rings.",
                0.12,
                0.01..=3.0,
            ),
            jingles: Dial::new(
                settings,
                "jingles",
                "How much of it is metal and not beads. 0 is a shaker, and from 0.5 up it is a \
                 tambourine or sleigh bells.",
                0.0,
                0.0..=1.0,
            ),
            width: Dial::new(
                settings,
                "width",
                "How far the beads spread from left to right. At 0 they are all in the middle.",
                0.0,
                0.0..=1.0,
            ),
        }
    }

    fn seconds(&self, note: &Note) -> f64 {
        self.swell.at(note.start) + self.decay.at(note.start)
    }

    fn strike(&self, mut hit: Hit) -> impl DrumSound + 'static {
        ShakerSound {
            hertz: self.tone.clone(),
            beads: self.beads.clone(),
            jingles: self.jingles.clone(),
            width: self.width.clone(),
            swell: self.swell.at(hit.start) * FAST_RATE,
            risen: 0.0,
            fall: Fall::new(self.decay.at(hit.start), 1.0),
            hiss: Hiss::new(hit.random.split()),
            metal: Metal::new(&mut hit.random),
            shell: StateVariable::new(),
            falling: Beads::new(hit.random),
            pitch: hit.pitch,
        }
    }
}

struct ShakerSound {
    pitch: Pitch,
    hertz: Dial,
    beads: Dial,
    jingles: Dial,
    width: Dial,
    /// How many samples it takes to swell at the higher rate, and how many of them are over.
    swell: f64,
    risen: f64,
    fall: Fall,
    hiss: Hiss,
    metal: Metal,
    /// Lets the jingles through at the pitch of the beads.
    shell: StateVariable,
    falling: Beads,
}

/// The energy of the beads that are being heard.
struct Beads {
    random: Random,
    /// How many beads should have fallen by now, and at which of these numbers the next one does.
    /// There is one between each two whole numbers. If each fell wherever it wants, some hits would
    /// have far more of them than others.
    fallen: f64,
    next: f64,
    /// None before the first one.
    energy: Option<f64>,
    /// The part of the energy that is left after each sample.
    left: f64,
}

impl Beads {
    fn new(mut random: Random) -> Self {
        Self {
            fallen: 0.0,
            next: random.part(),
            random,
            energy: None,
            left: libm::exp(-1.0 / (BEAD * FAST_RATE)),
        }
    }

    /// How loud the beads are in the next sample if some of them fall in a second.
    fn next(&mut self, per_second: f64) -> f64 {
        // Each bead has an energy from 0 to 1. This is one of them on top of all others that can be
        // heard at the same time, and so it is about as loud as they ever get.
        let full = f64::midpoint(1.0, per_second * BEAD);
        // The first beads are there when the shaker is hit.
        let mut energy = self.energy.unwrap_or(full) * self.left;
        self.fallen += per_second / FAST_RATE;
        if self.fallen >= self.next {
            energy += self.random.part();
            self.next = self.next.floor() + 1.0 + self.random.part();
        }
        self.energy = Some(energy);
        energy / full
    }
}

impl ShakerSound {
    /// How loud the shaker is in the next sample.
    fn level(&mut self) -> f64 {
        if self.risen < self.swell {
            self.risen += 1.0;
            self.risen / self.swell
        } else {
            self.fall.next()
        }
    }
}

impl DrumSound for ShakerSound {
    fn write(&mut self, start: Time, out: &mut [Frame]) {
        let (hertz, higher) = (self.hertz.values(start), self.pitch.times_higher(start));
        let (beads, jingles) = (self.beads.values(start), self.jingles.values(start));
        let widths = self.width.values(start);
        for (i, frames) in out.chunks_exact_mut(TIMES.into()).enumerate() {
            let edge = (hertz[i] * higher[i]).min(HIGHEST);
            let jingle = JINGLES * higher[i];
            let quiet = JINGLE_LEVEL / Metal::level_above(jingle, edge);
            let (loud, louder) = ((1.0 - jingles[i]).sqrt(), jingles[i].sqrt());
            for frame in frames {
                let level = LOUDNESS * self.level() * self.falling.next(beads[i]);
                let metal = self.metal.next(jingle) * quiet;
                let metal = self
                    .shell
                    .process([metal; 2], FilterShape::BandPass, slower(edge), Q);
                let hiss = self.hiss.next(edge, Q, widths[i]);
                *frame = [0, 1].map(|side| (hiss[side] * loud + metal[side] * louder) * level);
            }
        }
    }
}
