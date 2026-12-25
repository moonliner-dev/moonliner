//! How a sound is spread over low and high frequencies, in the ranges that producers talk
//! about.

use std::ops::Range;

use crate::spectrum::Spectrum;

/// Samples in the window that is split into frequencies. It is long, because the lowest range
/// is narrow.
const WINDOW: u16 = 16_384;

/// Windows that each sample is in. The fades of the windows then add up to the same everywhere.
const OVERLAP: usize = 4;

/// A range of frequencies.
#[derive(Clone, Debug, PartialEq)]
pub struct Band {
    /// What producers call it.
    pub name: &'static str,
    /// Where it starts and ends, in hertz.
    pub hertz: Range<f64>,
    /// How much of a finished mix is usually in it, in the unit of [`tone`].
    pub usual: Range<f64>,
}

/// The ranges, from low to high.
///
/// What is usual follows [Pestana and others (2013)](https://www.aes.org/e-lib/browse.cfm?elib=17010),
/// who averaged the spectra of hundreds of successful recordings: up to 100 Hz they are about
/// level, from there to 4 kHz every octave has 5 dB less in each hertz, and the ends fall off
/// faster. Mixes differ by some decibels from this, and quiet or sparse passages by more, so the
/// ranges are wide. Their width is a rule of thumb and not from the paper.
pub const BANDS: [Band; 6] = [
    band("sub", 20.0..60.0, -18.0..-6.0),
    band("bass", 60.0..250.0, -6.0..-1.0),
    band("low mids", 250.0..500.0, -12.0..-5.0),
    band("mids", 500.0..2000.0, -12.0..-5.0),
    band("presence", 2000.0..6000.0, -18.0..-9.0),
    band("air", 6000.0..20_000.0, -26.0..-13.0),
];

const fn band(name: &'static str, hertz: Range<f64>, usual: Range<f64>) -> Band {
    Band { name, hertz, usual }
}

/// Measures how much of a sound is in each of the [`BANDS`], in decibels, where 0 dB is all that
/// can be heard. A band without any sound is negative infinity. The result is `None` if there is
/// no sound at all.
#[must_use]
pub fn tone(audio: &[[f32; 2]]) -> Option<[f64; 6]> {
    let spectrum = Spectrum::new(WINDOW);
    let window = usize::from(WINDOW);
    // The silence at both ends puts every sample into the same number of windows.
    let silence = vec![[0.0; 2]; window];
    let padded = [&silence, audio, &silence].concat();

    let mut sums = [0.0; 6];
    for window in padded.windows(window).step_by(window / OVERLAP) {
        for (hertz, power) in spectrum.frequencies().zip(spectrum.powers(window)) {
            for (sum, band) in sums.iter_mut().zip(&BANDS) {
                if band.hertz.contains(&hertz) {
                    *sum += power;
                }
            }
        }
    }
    let all: f64 = sums.iter().sum();
    (all > 0.0).then(|| sums.map(|sum| 10.0 * libm::log10(sum / all)))
}
