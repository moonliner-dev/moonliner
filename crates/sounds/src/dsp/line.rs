//! A delay line, which plays a sound again a little later.

use std::array::from_fn;

use moonliner_engine::Frame;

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
        self.read_before(&Tap::new(ago), 0)
    }

    /// The sound this many whole samples before a place. If many lines are read at the same
    /// place between two samples, it only has to be worked out once.
    pub(crate) fn read_before(&self, tap: &Tap, samples: usize) -> [f64; N] {
        let last = self.next + 2 * self.frames.len() - tap.before - samples;
        let points: [_; POINTS] = from_fn(|i| self.frames[(last - i) % self.frames.len()]);
        from_fn(|sound| tap.between.read(points.map(|frame| frame[sound])))
    }
}

impl Line<2> {
    /// The sound this many samples ago, with a time of its own for each speaker.
    pub(crate) fn read_each(&self, ago: Frame) -> Frame {
        [0, 1].map(|side| self.read(ago[side])[side])
    }
}

/// A place in a line, which can be between two samples.
pub(crate) struct Tap {
    /// How many samples ago the newest of the points was.
    before: usize,
    /// The way from the point after the place to the one before it.
    between: Lagrange<POINTS>,
}

impl Tap {
    pub(crate) fn new(ago: f64) -> Self {
        let ago = ago.max(SHORTEST);
        Self {
            before: whole(ago) - 2,
            between: Lagrange::new(ago.fract()),
        }
    }
}
