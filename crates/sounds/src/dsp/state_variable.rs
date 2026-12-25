//! The state variable filter, which other filters are made of.
//!
//! The formulas are from Andrew Simper,
//! [*Solving the continuous SVF equations using trapezoidal integration and equivalent
//! currents*](https://www.cytomic.com/files/dsp/SvfLinearTrapOptimised2.pdf).

use std::{f64::consts::PI, ops::RangeInclusive};

use moonliner_engine::{Frame, SAMPLE_RATE};

use super::{Memo, gain, or_silence};

/// How sharp a filter is that is as flat as it can be, which is the square root of a half.
pub(crate) const FLAT_Q: f64 = 0.707;

/// How sharp the first half of a steep filter is, which is 1 / (2 cos(π / 8)). The other half
/// makes up for it. If that is as sharp as [`FLAT_Q`] divided by this, both together are as flat
/// as a filter can be, which is known as a Butterworth filter.
pub(crate) const FIRST_Q: f64 = 0.541_196_100_146_197;

/// The most seconds that a filter is waited for. What rings for longer is too low and too
/// sharp to be worth more silence at the end of a song.
pub(crate) const LONGEST_FILTER_TAIL: f64 = 4.0;

/// What a filter does to the sound around its frequency.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum FilterShape {
    /// Takes away what is above.
    LowPass,
    /// Takes away what is below.
    HighPass,
    /// Takes away what is further away.
    BandPass,
    /// Takes away what is close.
    Notch,
    /// Makes what is below louder, by this many decibels.
    LowShelf(f64),
    /// Makes what is close louder, by this many decibels.
    Bell(f64),
    /// Makes what is above louder, by this many decibels.
    HighShelf(f64),
}

/// Follows an analogue circuit with two capacitors.
///
/// All that it remembers is what the capacitors hold. That never grows by itself, however the
/// settings move, so they can be different on every sample. The usual form of a digital
/// filter remembers its last samples instead, and can click or blow up when it is moved.
///
/// The formulas of the paper multiply what the capacitors hold by 1 / `q` on the way out. When
/// `q` falls quickly, that makes a burst out of a sound that still rings. Here, the sound is
/// multiplied on the way in, which is the same as long as nothing moves.
#[derive(Clone)]
pub(crate) struct StateVariable {
    response: Memo<(FilterShape, f64, f64), Response>,
    /// What the two capacitors hold, for each speaker.
    held: [[f64; 2]; 2],
}

/// The numbers that a frame is worked out with, named as in the paper.
#[derive(Clone, Copy)]
struct Response {
    g: f64,
    k: f64,
    a: [f64; 3],
    /// How much of the input goes into each capacitor.
    into: [f64; 2],
    /// How much of the input, and of what comes out of each capacitor, is heard.
    m: [f64; 3],
}

impl StateVariable {
    pub(crate) fn new() -> Self {
        Self {
            response: Memo::new(),
            held: [[0.0; 2]; 2],
        }
    }

    /// The most seconds that the filter can go on after the sound has stopped, until it is 60 dB
    /// quieter. A sharp filter rings, and a very blunt one is slow. `stretch` is how many times
    /// sharper, blunter or lower the filter can be than its knobs say.
    pub(crate) fn tail_seconds(
        hertz: &RangeInclusive<f64>,
        q: &RangeInclusive<f64>,
        stretch: f64,
    ) -> f64 {
        let (bluntest, sharpest) = (q.start(), q.end());
        let waves = (2.2 * sharpest).max(1.1 / bluntest);
        waves * stretch / hertz.start()
    }

    /// Filters the next frame. `q` says how sharp the filter is.
    pub(crate) fn process(
        &mut self,
        frame: Frame,
        shape: FilterShape,
        hertz: f64,
        q: f64,
    ) -> Frame {
        let Response {
            a: [a1, a2, a3],
            into,
            m: [m0, m1, m2],
            ..
        } = self.response.get((shape, hertz, q), Response::of);
        self.each(frame, |v0, [first, second]| {
            let fed = second + into[1] * v0;
            let v3 = into[0] * v0 - fed;
            let v1 = a1 * first + a2 * v3;
            let v2 = fed + a2 * first + a3 * v3;
            (m0 * v0 + m1 * v1 + m2 * v2, [v1, v2])
        })
    }

    /// Filters the next frame, and holds the resonance down as it gets louder. This only makes a
    /// difference to a low pass and a high pass, because a band never gets louder than what goes
    /// in.
    ///
    /// The first capacitor leaks more the more it holds, as if there were diodes across it.
    /// `drive` says how much. A leak only ever takes energy away, so the filter stays as calm
    /// as without it.
    pub(crate) fn process_driven(
        &mut self,
        frame: Frame,
        shape: FilterShape,
        hertz: f64,
        q: f64,
        drive: f64,
    ) -> Frame {
        if !matches!(shape, FilterShape::LowPass | FilterShape::HighPass) {
            return self.process(frame, shape, hertz, q);
        }
        let Response { g, k, .. } = self.response.get((shape, hertz, q), Response::of);
        self.each(frame, |v0, [first, second]| {
            let pressure = drive * first;
            let leak = k + (1.0 + pressure * pressure).sqrt() - 1.0;
            let v1 = (first + g * (v0 - second)) / (1.0 + g * (g + leak));
            let v2 = second + g * v1;
            let filtered = if shape == FilterShape::LowPass {
                v2
            } else {
                v0 - leak * v1 - v2
            };
            (filtered, [v1, v2])
        })
    }

    /// Works out the next sample of each speaker. `next` gets the sample that goes in and what the
    /// capacitors hold, and returns the one that comes out and what goes through the capacitors.
    fn each(&mut self, mut frame: Frame, next: impl Fn(f64, [f64; 2]) -> (f64, [f64; 2])) -> Frame {
        for (sample, held) in frame.iter_mut().zip(&mut self.held) {
            let (filtered, [v1, v2]) = next(*sample, *held);
            *held = [2.0 * v1 - held[0], 2.0 * v2 - held[1]];
            // The two keep each other going, so they can only stop together.
            if or_silence(held[0].abs().max(held[1].abs())) == 0.0 {
                *held = [0.0; 2];
            }
            *sample = filtered;
        }
        frame
    }
}

impl Response {
    fn of((shape, hertz, q): (FilterShape, f64, f64)) -> Self {
        let g = libm::tan(PI * hertz / f64::from(SAMPLE_RATE));
        let k = 1.0 / q;
        let (g, k, into, m) = match shape {
            FilterShape::LowPass => (g, k, [1.0, 0.0], [0.0, 0.0, 1.0]),
            // This is the input without what is around the frequency and below it. The first
            // capacitor holds both, upside down.
            FilterShape::HighPass => (g, k, [-k, g], [1.0, 1.0, 0.0]),
            FilterShape::BandPass => (g, k, [k, 0.0], [0.0, 1.0, 0.0]),
            FilterShape::Notch => (g, k, [k, 0.0], [1.0, -1.0, 0.0]),
            FilterShape::LowShelf(db) => {
                let half = gain(db / 2.0);
                let m = [1.0, k * (half - 1.0), half * half - 1.0];
                (g / half.sqrt(), k, [1.0, 0.0], m)
            }
            FilterShape::Bell(db) => {
                let half = gain(db / 2.0);
                let k = k / half;
                (g, k, [k, 0.0], [1.0, half * half - 1.0, 0.0])
            }
            FilterShape::HighShelf(db) => {
                let half = gain(db / 2.0);
                let m = [half * half, k * (1.0 - half) * half, 1.0 - half * half];
                (g * half.sqrt(), k, [1.0, 0.0], m)
            }
        };
        let a1 = 1.0 / (1.0 + g * (g + k));
        let a2 = g * a1;
        let a3 = g * a2;
        Self {
            g,
            k,
            a: [a1, a2, a3],
            into,
            m,
        }
    }
}
