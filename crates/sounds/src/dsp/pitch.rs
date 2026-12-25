//! Pitches, and how far they are apart.

/// How many times higher a pitch is after some semitones.
pub(crate) fn ratio(semitones: f64) -> f64 {
    libm::exp2(semitones / 12.0)
}

/// How many octaves one frequency is above another.
pub(crate) fn octaves(hertz: f64, other: f64) -> f64 {
    libm::log2(hertz / other)
}
