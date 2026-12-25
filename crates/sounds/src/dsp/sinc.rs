//! What a sound does between its samples.
//!
//! The formulas are from J. O. Smith, [*Spectral Audio Signal
//! Processing*](https://ccrma.stanford.edu/~jos/sasp/Kaiser_Window.html).

use std::f64::consts::PI;

/// How much of a sample is heard at a point that is `distance` samples away from it.
///
/// The sound at any point is all samples together, each times this weight. This is a sinc with
/// a Kaiser window, which leaves out all samples from `reach` on. A higher `beta` makes the
/// ends of the window rounder.
#[must_use]
pub fn windowed_sinc(distance: f64, reach: f64, beta: f64) -> f64 {
    let way = distance / reach;
    if distance == 0.0 {
        return 1.0;
    }
    if way.abs() >= 1.0 {
        return 0.0;
    }
    let window = bessel(beta * (1.0 - way * way).sqrt()) / bessel(beta);
    libm::sin(PI * distance) / (PI * distance) * window
}

/// The modified Bessel function of the first kind and order 0, as the sum of its series.
fn bessel(x: f64) -> f64 {
    let mut term = 1.0;
    let mut sum = 0.0;
    for i in 1..30 {
        sum += term;
        term *= (x / 2.0 / f64::from(i)) * (x / 2.0 / f64::from(i));
    }
    sum
}
