//! Loudness in the unit that everybody knows.

/// What to multiply a sound by to make it louder by some decibels.
pub(crate) fn gain(db: f64) -> f64 {
    libm::pow(10.0, db / 20.0)
}
