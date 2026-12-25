//! The bass drum.

use moonliner_engine::{Control, Frame, Note, Settings, Time};

use super::{Click, ClickKnobs, Dive, DrumKind, DrumSound, Fall, Hit, Pitch, Sine, per_hit};
use crate::{
    controls::{Dial, Mode, Phrase, Phrasing},
    dsp::{OnePole, TIMES, slower},
};

/// A sine wave whose pitch falls quickly, with a click in front, and driven as a whole.
///
/// The TR-808 lets a circuit ring that starts more than an octave higher, and the TR-909 lets the
/// pitch of an oscillator fall. See K. J. Werner, J. S. Abel and J. O. Smith, [*A
/// physically-informed, circuit-bendable, digital model of the Roland TR-808 bass drum
/// circuit*](https://dafx.de/paper-archive/details/hwkd1Lfe8vmtOxCEjsNY-g), and G. Reid,
/// [*Practical bass drum
/// synthesis*](https://www.soundonsound.com/techniques/practical-bass-drum-synthesis).
pub(crate) struct Kick {
    drop: Control,
    drop_seconds: Control,
    drop_curve: Control,
    decay: Control,
    decay_curve: Control,
    click: ClickKnobs,
    high_cut: Dial,
    stops_with_note: bool,
    phrasing: Phrasing,
}

impl DrumKind for Kick {
    const NUMBER: u64 = 5;
    const LEVEL_DB: f64 = 0.0;
    const EDGE: f64 = 500.0;
    const DULLNESS: f64 = 1.0;
    const DRIVE: f64 = 4.0;
    const AVERAGE: f64 = 1.0;
    const ABOUT_DRIVE: &str = "How hard the drum is driven. 6 makes it fuller, 18 rough and \
         louder, and from 30 up it is the distorted tone of hardtekk and gabber.";
    const VARIATION: f64 = 0.0;

    fn new(settings: &mut Settings<'_>) -> Self {
        Self {
            drop: per_hit(
                settings,
                "dropSemitones",
                "How far above the note the drum starts before its pitch falls, which is what \
                 punches. 0 is a plain bass, 22 the round thump of an 808, 36 a house or techno \
                 kick, and from 60 up it zaps like a laser.",
                36.0,
                0.0..=84.0,
            ),
            drop_seconds: per_hit(
                settings,
                "dropSeconds",
                "How long the pitch takes to fall to the note. 0.03 is a short knock, 0.1 a \
                 punch, and from 0.3 up the fall is heard as a dive.",
                0.07,
                0.002..=2.0,
            ),
            drop_curve: per_hit(
                settings,
                "dropCurve",
                "How the pitch falls. At 1 it falls fast at first, which is tight and hard. At 0 \
                 it falls evenly, which is rounder, and below 0 it stays up and falls late.",
                1.0,
                -1.0..=1.0,
            ),
            decay: per_hit(
                settings,
                "decaySeconds",
                "How long the drum rings. 0.2 is dry, 0.5 fills the time to the next beat, and an \
                 808 bass needs 1 or more.",
                0.5,
                0.02..=10.0,
            ),
            decay_curve: per_hit(
                settings,
                "decayCurve",
                "How the drum fades. At 1 it falls fast at first and rings out softly, like an \
                 808. At 0 it falls evenly, and below 0 it stays loud and stops suddenly, like \
                 the kicks of hard dance music.",
                0.4,
                -1.0..=1.0,
            ),
            click: ClickKnobs::new(settings, 0.875, 3000.0),
            high_cut: Dial::ratio(
                settings,
                "highCutHz",
                "Takes away what is above this, which matters most if the drum is driven hard. 300 \
                 leaves a deep thud, and 20000 leaves all of its bite.",
                10_000.0,
                50.0..=20_000.0,
            ),
            stops_with_note: settings.choice(
                "stops",
                "What ends the drum. `byItself` lets it ring for as long as it decays, however \
                 short the note is. `withNote` also stops it when the note ends, so that an 808 \
                 bass can have rests.",
                &[("byItself", false), ("withNote", true)],
            ),
            // Two bass tones at once would sound muddy, and could cancel each other out.
            phrasing: Phrasing::new(settings, Mode::Choke, 0),
        }
    }

    fn seconds(&self, note: &Note) -> f64 {
        self.decay.at(note.start)
    }

    fn phrasing(&self) -> Option<&Phrasing> {
        Some(&self.phrasing)
    }

    fn stop(&self, phrase: &Phrase, _notes: &[Note], _index: usize) -> Option<Time> {
        let end = self.stops_with_note.then_some(phrase.end);
        phrase.stop().into_iter().chain(end).min()
    }

    fn strike(&self, mut hit: Hit) -> impl DrumSound + 'static {
        let level = Fall::new(hit.seconds, self.decay_curve.at(hit.start));
        KickSound {
            dive: Dive::new(
                self.drop.at(hit.start),
                self.drop_seconds.at(hit.start),
                self.drop_curve.at(hit.start),
            ),
            level: level.clone(),
            driven_level: level,
            click: self.click.start(&mut hit),
            high_cut: self.high_cut.clone(),
            below_high_cut: OnePole::new(),
            wave: Sine::new(),
            pitch: hit.pitch,
        }
    }
}

struct KickSound {
    pitch: Pitch,
    dive: Dive,
    level: Fall,
    /// The same for what comes out of the drive.
    driven_level: Fall,
    click: Click,
    high_cut: Dial,
    below_high_cut: OnePole<2>,
    wave: Sine,
}

impl DrumSound for KickSound {
    fn write(&mut self, start: Time, out: &mut [Frame]) {
        let hertz = self.pitch.hertz(start);
        for (i, frames) in out.chunks_exact_mut(TIMES.into()).enumerate() {
            for frame in frames {
                let hertz = hertz[i] * self.dive.next();
                let body = self.wave.next(hertz) * self.level.next().sqrt();
                *frame = [body; 2];
            }
        }
        self.click.add_to(start, out);
    }

    /// Half of the fade comes after the drive. A drum that is driven hard then still fades, and
    /// still gets cleaner while it does.
    fn finish(&mut self, start: Time, out: &mut [Frame]) {
        let high_cuts = self.high_cut.values(start);
        for (frames, hertz) in out.chunks_exact_mut(TIMES.into()).zip(high_cuts) {
            for frame in frames {
                let fade = self.driven_level.next().sqrt();
                *frame = self
                    .below_high_cut
                    .below(frame.map(|sample| sample * fade), slower(hertz));
            }
        }
    }
}
