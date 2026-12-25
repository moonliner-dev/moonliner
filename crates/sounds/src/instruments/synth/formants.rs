//! The vowels.
//!
//! A mouth makes some frequencies louder, which are called formants. The first three are
//! enough to tell the vowels apart.

use std::array::from_fn;

use crate::dsp::whole;

/// How many formants each vowel has here.
const FORMANTS: usize = 3;

/// The formants of each vowel in hertz: those in *father*, *bet*, *see*, *law* and *boot*.
///
/// They are the averages for men from G. E. Peterson and H. L. Barney, [*Control methods used
/// in a study of the vowels*](https://doi.org/10.1121/1.1906875).
const VOWELS: [[f64; FORMANTS]; 5] = [
    [730.0, 1090.0, 2440.0],
    [530.0, 1840.0, 2480.0],
    [270.0, 2290.0, 3010.0],
    [570.0, 840.0, 2410.0],
    [300.0, 870.0, 2240.0],
];

/// How wide each formant is in hertz, and how loud. These are usual values in D. H. Klatt,
/// [*Software for a cascade/parallel formant synthesizer*](https://doi.org/10.1121/1.383940).
const WIDTHS: [f64; FORMANTS] = [60.0, 90.0, 150.0];
const LEVELS: [f64; FORMANTS] = [1.0, 0.5, 0.25];

#[derive(Clone, Copy)]
pub(super) struct Formant {
    pub(super) hertz: f64,
    /// How narrow it is.
    pub(super) q: f64,
    pub(super) level: f64,
}

/// The formants on the way through all the vowels, from 0 to 1.
pub(super) fn formants(way: f64) -> [Formant; FORMANTS] {
    let place = way * 4.0;
    let from = whole(place).min(3);
    let way = place - [0.0, 1.0, 2.0, 3.0][from];
    let (from, to) = (VOWELS[from], VOWELS[from + 1]);
    from_fn(|i| {
        let hertz = from[i] * libm::pow(to[i] / from[i], way);
        Formant {
            hertz,
            q: hertz / WIDTHS[i],
            level: LEVELS[i],
        }
    })
}
