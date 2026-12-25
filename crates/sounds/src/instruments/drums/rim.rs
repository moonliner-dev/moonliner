//! The rim of a drum.

use moonliner_engine::{Control, Frame, Note, Settings, Time};

use super::{Click, ClickKnobs, DrumKind, DrumSound, Fall, Hit, Pitch, Sine, per_hit};
use crate::{controls::Dial, dsp::TIMES};

/// A stick on the edge of a drum: a high tone for the stick, a low one for the drum, and both
/// are over at once.
///
/// The rim shot of the TR-808 has tones of 1710 and 457 Hz, which are over after 12 ms, and its
/// claves have one of 2420 Hz. This is what the public domain recordings of one by M. Fischer
/// have.
pub(crate) struct Rim {
    stick: Dial,
    shell: Dial,
    shell_level: Dial,
    decay: Control,
    click: ClickKnobs,
}

impl DrumKind for Rim {
    const NUMBER: u64 = 6;
    const LEVEL_DB: f64 = 0.0;
    const EDGE: f64 = 2000.0;
    const DULLNESS: f64 = 0.5;
    const DRIVE: f64 = 6.0;
    const AVERAGE: f64 = 1.0;
    const ABOUT_DRIVE: &str =
        "How hard the rim is driven. More of it is louder, harder and more metallic.";
    const VARIATION: f64 = 0.1;

    fn new(settings: &mut Settings<'_>) -> Self {
        Self {
            stick: Dial::ratio(
                settings,
                "tuneHz",
                "The pitch of the stick. 800 is a wood block, 1700 a rim shot, and 2500 claves.",
                1700.0,
                200.0..=8000.0,
            ),
            shell: Dial::ratio(
                settings,
                "shellHz",
                "The pitch of the drum below the stick. 250 is a deep snare drum, and 450 a small \
                 one.",
                450.0,
                80.0..=2000.0,
            ),
            shell_level: Dial::new(
                settings,
                "shellLevel",
                "How much of the drum is heard. At 0 only the stick is left, like claves or a \
                 wood block.",
                0.5,
                0.0..=1.0,
            ),
            decay: per_hit(
                settings,
                "decaySeconds",
                "How long it rings. 0.02 is a dry tick, and from 0.15 up the tones can be heard as \
                 notes.",
                0.035,
                0.005..=1.0,
            ),
            click: ClickKnobs::new(settings, 0.75, 4000.0),
        }
    }

    fn seconds(&self, note: &Note) -> f64 {
        self.decay.at(note.start)
    }

    fn strike(&self, mut hit: Hit) -> impl DrumSound + 'static {
        RimSound {
            stick_hertz: self.stick.clone(),
            shell_hertz: self.shell.clone(),
            shell_level: self.shell_level.clone(),
            stick: Sine::new(),
            shell: Sine::new(),
            fall: Fall::new(hit.seconds, 1.0),
            click: self.click.start(&mut hit),
            pitch: hit.pitch,
        }
    }
}

struct RimSound {
    pitch: Pitch,
    stick_hertz: Dial,
    shell_hertz: Dial,
    shell_level: Dial,
    stick: Sine,
    shell: Sine,
    fall: Fall,
    click: Click,
}

impl DrumSound for RimSound {
    fn write(&mut self, start: Time, out: &mut [Frame]) {
        let higher = self.pitch.times_higher(start);
        let sticks = self.stick_hertz.values(start);
        let shells = self.shell_hertz.values(start);
        let shell_levels = self.shell_level.values(start);
        for (i, frames) in out.chunks_exact_mut(TIMES.into()).enumerate() {
            for frame in frames {
                let stick = self.stick.next(sticks[i] * higher[i]);
                let shell = self.shell.next(shells[i] * higher[i]) * shell_levels[i];
                let tones = (stick + shell) * self.fall.next();
                *frame = [tones; 2];
            }
        }
        self.click.add_to(start, out);
    }
}
