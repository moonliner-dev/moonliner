//! The simplest filter, which other sounds are made of.
//!
//! The formulas are from Vadim Zavalishin, [*The Art of VA Filter
//! Design*](https://www.native-instruments.com/fileadmin/ni_media/downloads/pdf/VAFilterDesign_2.1.0.pdf),
//! section 3.10.

use std::{
    f64::consts::{PI, TAU},
    ops::RangeInclusive,
};

use moonliner_engine::SAMPLE_RATE;

use super::{Memo, UNTIL_SILENT, or_silence};

/// A low-pass filter that follows an analogue circuit with one capacitor, for each of some sounds.
/// What is above its frequency gets quieter by 6 dB with each octave.
///
/// All that it remembers is what the capacitors hold, so the frequency can be different on
/// every sample.
#[derive(Clone)]
pub(crate) struct OnePole<const N: usize> {
    openness: Memo<f64, f64>,
    held: [f64; N],
}

impl<const N: usize> OnePole<N> {
    pub(crate) fn new() -> Self {
        Self {
            openness: Memo::new(),
            held: [0.0; N],
        }
    }

    /// Seconds that the filter goes on after the sound has stopped, wherever its knob is.
    pub(crate) fn tail_seconds(hertz: &RangeInclusive<f64>) -> f64 {
        UNTIL_SILENT / (TAU * hertz.start())
    }

    /// What the capacitors hold.
    pub(crate) fn held(&self) -> [f64; N] {
        self.held
    }

    /// The part of the next samples that is below a frequency. What is left of them is the part
    /// above it.
    pub(crate) fn below(&mut self, samples: [f64; N], hertz: f64) -> [f64; N] {
        let openness = self.openness.get(hertz, openness);
        self.below_each(samples, [openness; N])
    }

    /// The same if each sound has a frequency of its own, given by its [`openness`].
    pub(crate) fn below_each(&mut self, samples: [f64; N], openness: [f64; N]) -> [f64; N] {
        let mut below = samples;
        for ((sample, held), openness) in below.iter_mut().zip(&mut self.held).zip(openness) {
            let change = (*sample - *held) * openness;
            *sample = *held + change;
            *held = or_silence(*sample + change);
        }
        below
    }
}

/// How far a filter is open at a frequency, from 0 to 1.
pub(crate) fn openness(hertz: f64) -> f64 {
    open_to(warp(hertz))
}

/// The same for a frequency on the analogue circuit.
pub(crate) fn open_to(warped: f64) -> f64 {
    warped / (1.0 + warped)
}

/// Where a frequency is found on the analogue circuit. The digital one has to fit all
/// frequencies up to infinity below half the sample rate.
pub(crate) fn warp(hertz: f64) -> f64 {
    libm::tan(PI * hertz / f64::from(SAMPLE_RATE))
}
