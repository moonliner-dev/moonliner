//! A plain tone, which stands in for every instrument until there are real ones.

use std::f64::consts::TAU;

/// Seconds that a note takes to reach full level.
const ATTACK: f64 = 0.005;

/// Seconds that a note takes to fade out after it is let go.
pub(crate) const RELEASE: f64 = 0.05;

/// One note played as a tone.
pub(crate) struct Tone {
    /// The frequency in hertz.
    frequency: f64,
    /// Seconds until the note is let go.
    held: f64,
}

impl Tone {
    /// Pitch 69 is A at 440 Hz, and 12 higher is an octave above it.
    pub(crate) fn new(pitch: f64, held: f64) -> Self {
        Self {
            frequency: 440.0 * libm::exp2((pitch - 69.0) / 12.0),
            held,
        }
    }

    /// The level at a time in seconds since the note started.
    pub(crate) fn level(&self, time: f64) -> f64 {
        let rise = (time / ATTACK).min(1.0);
        let fall = ((self.held + RELEASE - time) / RELEASE).clamp(0.0, 1.0);
        libm::sin(TAU * self.frequency * time) * rise * fall
    }
}
