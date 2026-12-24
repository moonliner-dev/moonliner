//! Splitting a short piece of sound into its frequencies.

use std::f64::consts::TAU;

use crate::complex::{Complex, add, multiply, power, subtract};

/// Finds how much power a window of sound has at each frequency, with a Fourier
/// transform.
pub(crate) struct Spectrum {
    /// Fades the window in and out, so that its edges don't sound like clicks.
    fade: Vec<f64>,
    /// The points of a circle, as many as the window has samples.
    circle: Vec<Complex>,
}

impl Spectrum {
    /// Prepares for windows of `size` samples, which must be a power of 2.
    pub(crate) fn new(size: u16) -> Self {
        let turns = (0..size).map(|i| f64::from(i) / f64::from(size));
        let fade: Vec<f64> = turns.clone().map(|t| 1.0 - libm::cos(TAU * t)).collect();
        // Makes the powers at all frequencies add up to the average power of the sound.
        let scale = 1.0 / f64::from(size) / 1.5_f64.sqrt();
        Self {
            fade: fade.into_iter().map(|level| level * scale).collect(),
            circle: turns
                .map(|t| [libm::cos(TAU * t), -libm::sin(TAU * t)])
                .collect(),
        }
    }

    /// The power at each frequency, with both speakers added together. The first is at
    /// 0 Hz, the last at 24 kHz, and the others are evenly spaced between them.
    pub(crate) fn powers(&self, window: &[[f32; 2]]) -> Vec<f64> {
        // One transform does both speakers. The left is the real part and the right the
        // imaginary part, and their powers only add up once both halves are added.
        let faded = window.iter().zip(&self.fade);
        let transformed = self.transform(
            faded
                .map(|(frame, fade)| frame.map(|sample| f64::from(sample) * fade))
                .collect(),
        );
        let (low, high) = transformed.split_at(transformed.len() / 2);
        let mut powers: Vec<f64> = low.iter().copied().map(power).collect();
        powers.push(0.0);
        for (sum, &value) in powers.iter_mut().skip(1).rev().zip(high) {
            *sum += power(value);
        }
        powers
    }

    /// The Stockham form of the fast Fourier transform, as in [Johnson and Frigo
    /// (2008)](https://math.mit.edu/~stevenj/papers/JohnsonFr08-burrus.pdf).
    fn transform(&self, mut from: Vec<Complex>) -> Vec<Complex> {
        let half = from.len() / 2;
        let mut to = from.clone();
        let mut done = 1;
        while done <= half {
            for start in (0..half).step_by(done) {
                for i in start..start + done {
                    let (a, b) = (from[i], from[i + half]);
                    to[start + i] = add(a, b);
                    to[start + i + done] = multiply(subtract(a, b), self.circle[start]);
                }
            }
            std::mem::swap(&mut from, &mut to);
            done *= 2;
        }
        from
    }
}
