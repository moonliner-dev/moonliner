//! Splitting a short piece of sound into its frequencies.

use std::{f64::consts::TAU, mem};

use crate::SAMPLE_RATE;

/// A real part and an imaginary part.
type Complex = [f64; 2];

/// Finds how much power a window of sound has at each frequency, with a Fourier transform.
pub(crate) struct Spectrum {
    /// Fades the window in and out, so that its edges don't sound like clicks.
    fade: Vec<f64>,
    /// The points of a circle, as many as the window has samples.
    circle: Vec<Complex>,
    /// Hertz from one frequency to the next.
    apart: f64,
}

impl Spectrum {
    /// Prepares for windows of `size` samples, which must be a power of 4.
    pub(crate) fn new(size: u16) -> Self {
        let turns = (0..size).map(|i| TAU * f64::from(i) / f64::from(size));
        // The powers of all frequencies then add up to the average power of the sound.
        let scale = 1.0 / (f64::from(size) * 1.5_f64.sqrt());
        Self {
            fade: turns
                .clone()
                .map(|angle| (1.0 - libm::cos(angle)) * scale)
                .collect(),
            circle: turns
                .map(|angle| [libm::cos(angle), -libm::sin(angle)])
                .collect(),
            apart: f64::from(SAMPLE_RATE) / f64::from(size),
        }
    }

    /// The frequency of each power, in hertz.
    pub(crate) fn frequencies(&self) -> impl Iterator<Item = f64> {
        let count = self.fade.len() / 2;
        (0_u16..).take(count).map(|i| f64::from(i) * self.apart)
    }

    /// The power at each frequency, with both speakers added together. The frequencies are
    /// evenly spaced from 0 Hz to 24 kHz.
    pub(crate) fn powers(&self, window: &[[f32; 2]]) -> Vec<f64> {
        // One transform does both speakers. The left is the real part and the right the
        // imaginary part, and their powers only add up once both halves are added.
        let faded = window
            .iter()
            .zip(&self.fade)
            .map(|(frame, fade)| frame.map(|sample| f64::from(sample) * fade));
        let transformed = self.transform(faded.collect());
        let (low, high) = transformed.split_at(transformed.len() / 2);
        let mut powers: Vec<f64> = low.iter().map(power).collect();
        for (sum, value) in powers[1..].iter_mut().zip(high.iter().rev()) {
            *sum += power(value);
        }
        powers
    }

    /// The Stockham form of the fast Fourier transform, as in [Johnson and Frigo
    /// (2008)](https://math.mit.edu/~stevenj/papers/JohnsonFr08-burrus.pdf), in steps of 4.
    fn transform(&self, mut from: Vec<Complex>) -> Vec<Complex> {
        let quarter = from.len() / 4;
        let mut to = from.clone();
        let mut done = 1;
        while done <= quarter {
            let (first, second) = from.split_at(2 * quarter);
            let ((a, b), (c, d)) = (first.split_at(quarter), second.split_at(quarter));
            for (i, out) in to.chunks_exact_mut(4 * done).enumerate() {
                let turns = [1, 2, 3].map(|times| self.circle[times * i * done]);
                let inputs = [a, b, c, d].map(|part| &part[i * done..(i + 1) * done]);
                butterflies(inputs, turns, out);
            }
            mem::swap(&mut from, &mut to);
            done *= 4;
        }
        from
    }
}

/// Transforms four numbers at a time.
fn butterflies(
    [a, b, c, d]: [&[Complex]; 4],
    [once, twice, thrice]: [Complex; 3],
    out: &mut [Complex],
) {
    let (first, second) = out.split_at_mut(out.len() / 2);
    let (out_a, out_b) = first.split_at_mut(a.len());
    let (out_c, out_d) = second.split_at_mut(a.len());
    let inputs = a.iter().zip(b).zip(c.iter().zip(d));
    let outputs = out_a.iter_mut().zip(out_b).zip(out_c.iter_mut().zip(out_d));
    for (((a, b), (c, d)), ((out_a, out_b), (out_c, out_d))) in inputs.zip(outputs) {
        let (sum, difference) = ([a[0] + c[0], a[1] + c[1]], [a[0] - c[0], a[1] - c[1]]);
        let other_sum = [b[0] + d[0], b[1] + d[1]];
        // The difference of the other two, a quarter turn back.
        let turned = [b[1] - d[1], d[0] - b[0]];
        *out_a = [sum[0] + other_sum[0], sum[1] + other_sum[1]];
        *out_b = multiply([difference[0] + turned[0], difference[1] + turned[1]], once);
        *out_c = multiply([sum[0] - other_sum[0], sum[1] - other_sum[1]], twice);
        *out_d = multiply(
            [difference[0] - turned[0], difference[1] - turned[1]],
            thrice,
        );
    }
}

fn multiply([a, b]: Complex, [c, d]: Complex) -> Complex {
    [a * c - b * d, a * d + b * c]
}

/// The square of the length, which for a tone is its power.
fn power([re, im]: &Complex) -> f64 {
    re * re + im * im
}
