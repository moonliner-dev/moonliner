//! Holding a sound back by a time that never changes.

use std::mem;

/// Holds samples or frames back in a circular buffer.
pub(crate) struct FixedDelay<T> {
    held: Vec<T>,
    /// The place of the oldest one.
    oldest: usize,
}

impl<T: Copy + Default> FixedDelay<T> {
    pub(crate) fn new(length: usize) -> Self {
        Self {
            held: vec![T::default(); length],
            oldest: 0,
        }
    }

    /// Takes the newest in, and lets the oldest out.
    pub(crate) fn process(&mut self, newest: T) -> T {
        let Some(held) = self.held.get_mut(self.oldest) else {
            return newest;
        };
        let oldest = mem::replace(held, newest);
        self.oldest = (self.oldest + 1) % self.held.len();
        oldest
    }
}
