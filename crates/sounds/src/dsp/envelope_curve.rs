//! The curve along which sounds fade.

/// How far the steepest curve falls by the time it is over, which is 60 dB. That is how the
/// decay of a sound is usually measured.
const STEEPEST: f64 = 6.907_755_278_982_137;

/// Bends a straight way from 0 to 1.
#[derive(Clone, Copy)]
pub(crate) struct EnvelopeCurve {
    steepness: f64,
    /// One over the whole way of the curve before it is made to end at 1.
    scale: f64,
}

impl EnvelopeCurve {
    /// At a curve of 1, the way that is left gets shorter by the same ratio in the same time, as
    /// the sound of a string or of an electronic part does. At 0 it stays straight, and at -1 it
    /// starts slowly and then moves ever faster.
    pub(crate) fn new(curve: f64) -> Self {
        let steepness = STEEPEST * curve;
        Self {
            steepness,
            scale: 1.0 / libm::expm1(-steepness),
        }
    }

    pub(crate) fn at(self, way: f64) -> f64 {
        if self.steepness.abs() < 1e-6 {
            return way;
        }
        libm::expm1(-self.steepness * way) * self.scale
    }
}
