//! A plain tone.

use std::f64::consts::TAU;

use moonliner_engine::{Frame, Instrument, Note, SAMPLE_RATE, Sample, Settings, Voice, samples};

/// A sine wave, which is the simplest sound there is. It has no overtones.
pub(crate) struct Tone {
    /// Samples that a note takes to reach full level.
    attack: Sample,
    /// Samples that a note takes to fade out after it is let go.
    release: Sample,
}

impl Tone {
    pub(crate) fn new(settings: &mut Settings<'_>) -> Self {
        // Anything shorter would click.
        Self {
            attack: samples(settings.fixed("attackSeconds", 0.005, 0.001..=10.0)),
            release: samples(settings.fixed("releaseSeconds", 0.05, 0.001..=10.0)),
        }
    }
}

impl Instrument for Tone {
    fn play(&self, note: Note) -> Box<dyn Voice> {
        Box::new(ToneVoice {
            attack: f64::from(self.attack),
            release: f64::from(self.release),
            end: note.end + self.release,
            // The square makes soft notes fall away as they do on a real instrument.
            level: note.velocity * note.velocity,
            turns: 0.0,
            note,
        })
    }
}

struct ToneVoice {
    note: Note,
    attack: f64,
    release: f64,
    end: Sample,
    level: f64,
    /// How often the wave has gone up and down.
    turns: f64,
}

impl Voice for ToneVoice {
    fn end(&self) -> Sample {
        self.end
    }

    fn process(&mut self, start: Sample, out: &mut [Frame]) {
        let frequency = self.note.frequency.values(start);
        for ((frame, hertz), now) in out.iter_mut().zip(frequency).zip(start..) {
            let rise = (f64::from(now - self.note.start) / self.attack).min(1.0);
            let fall = (f64::from(self.end - now) / self.release).min(1.0);
            let wave = libm::sin(TAU * self.turns);
            *frame = [wave * rise * fall * self.level; 2];
            self.turns += hertz / f64::from(SAMPLE_RATE);
        }
    }
}
