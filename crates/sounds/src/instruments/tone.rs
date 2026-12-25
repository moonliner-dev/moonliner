//! A plain tone.

use std::f64::consts::TAU;

use moonliner_engine::{
    Control, Frame, Instrument, Note, SAMPLE_RATE, Settings, Time, Voice, samples,
};

/// A sine wave, which is the simplest sound there is. It has no overtones.
pub(crate) struct Tone {
    attack: Control,
    release: Control,
}

impl Tone {
    pub(crate) fn new(settings: &mut Settings<'_>) -> Self {
        // Anything shorter would click.
        Self {
            attack: settings.number(
                "attackSeconds",
                "How long a note takes to reach its full level.",
                0.005,
                0.001..=10.0,
            ),
            release: settings.number(
                "releaseSeconds",
                "How long a note takes to fade out after it is let go.",
                0.05,
                0.001..=10.0,
            ),
        }
    }
}

impl Instrument for Tone {
    fn end(&self, notes: &[Note], index: usize) -> Time {
        let end = notes[index].end;
        end + samples(self.release.at(end))
    }

    fn play(&self, notes: &[Note], index: usize) -> Box<dyn Voice> {
        let note = notes[index].clone();
        let end = self.end(notes, index);
        Box::new(ToneVoice {
            attack: f64::from(samples(self.attack.at(note.start))),
            release: f64::from(end - note.end),
            end,
            // The square makes soft notes fall away as they do on a real instrument.
            level: note.velocity * note.velocity,
            turns: 0.0,
            note,
        })
    }
}

struct ToneVoice {
    note: Note,
    /// Samples that the note takes to reach full level.
    attack: f64,
    /// Samples that the note takes to fade out.
    release: f64,
    end: Time,
    level: f64,
    /// How often the wave has gone up and down.
    turns: f64,
}

impl Voice for ToneVoice {
    fn process(&mut self, start: Time, out: &mut [Frame]) {
        let frequency = self.note.frequency.values(start);
        for ((frame, hertz), now) in out.iter_mut().zip(frequency).zip(start..) {
            let rise = (f64::from(now - self.note.start) / self.attack).min(1.0);
            let fall = (f64::from(self.end - now) / self.release).min(1.0);
            // Above half the sample rate, the samples would describe a lower tone instead.
            let is_possible = hertz < f64::from(SAMPLE_RATE / 2);
            let wave = if is_possible {
                libm::sin(TAU * self.turns)
            } else {
                0.0
            };
            *frame = [wave * rise * fall * self.level; 2];
            self.turns += hertz / f64::from(SAMPLE_RATE);
        }
    }
}
