//! How loud a sound is, and where it sits between the speakers.

use std::f64::consts::FRAC_PI_4;

/// The gain of a level in decibels. 0 dB is 1, and every 20 dB is a factor of 10.
pub(crate) fn from_db(db: f64) -> f64 {
    libm::pow(10.0, db / 20.0)
}

/// The gain of a velocity. The square makes soft notes fall away as they do on a real
/// instrument, where a plain scale would leave them too loud.
pub(crate) fn from_velocity(velocity: f64) -> f64 {
    velocity * velocity
}

/// The gains of the left and right speakers for a pan from -1 to 1.
///
/// The two always add up to the same power, so a sound doesn't get louder or softer
/// as it moves.
pub(crate) fn from_pan(pan: f64) -> [f64; 2] {
    let angle = (pan + 1.0) * FRAC_PI_4;
    [libm::cos(angle), libm::sin(angle)]
}
