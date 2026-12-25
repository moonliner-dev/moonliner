//! A delay line, which plays a sound again a little later.

use std::array::from_fn;

use super::{Lagrange, whole};

/// How many points are read around a place between two samples.
const POINTS: usize = 6;

/// The least number of samples that a sound can be held back by, because there have to be
/// points on both sides of the place that is read.
const SHORTEST: f64 = 3.0;

/// Remembers the last samples of some sounds. It can also be read between two of them, which is
/// known as a fractional delay.
#[derive(Clone)]
pub(crate) struct Line<const N: usize> {
    /// The samples, as a circular buffer. Its size is a power of two, so that places are quick
    /// to find.
    frames: Vec<[f64; N]>,
    /// Where the next frame goes.
    next: usize,
}

impl<const N: usize> Line<N> {
    /// A line that can hold the sound back by up to this many samples.
    pub(crate) fn new(longest: f64) -> Self {
        let points = whole(longest) + POINTS;
        Self {
            frames: vec![[0.0; N]; points.next_power_of_two()],
            next: 0,
        }
    }

    pub(crate) fn write(&mut self, frame: [f64; N]) {
        self.frames[self.next] = frame;
        self.next = (self.next + 1) % self.frames.len();
    }

    /// The sound this many samples before the frame that is written next.
    pub(crate) fn read(&self, ago: f64) -> [f64; N] {
        let ago = ago.max(SHORTEST);
        // The newest of the points is two samples after the place.
        let last = self.next + self.frames.len() + 2 - whole(ago);
        let points: [_; POINTS] =
            from_fn(|i| self.frames[(last + self.frames.len() - i) % self.frames.len()]);
        let between = Lagrange::new(ago.fract());
        from_fn(|sound| between.read(points.map(|frame| frame[sound])))
    }
}
