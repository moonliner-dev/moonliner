//! Numbers that look random, and are the same in every render.

use moonliner_engine::Note;

/// What the state grows by from one number to the next.
const STEP: u64 = 0x9e37_79b9_7f4a_7c15;

/// Makes random numbers from a seed.
///
/// This is `SplitMix64` by G. L. Steele, D. Lea and C. H. Flood, [*Fast splittable
/// pseudorandom number generators*](https://doi.org/10.1145/2660193.2660195).
#[derive(Clone)]
pub(crate) struct Random(u64);

impl Random {
    pub(crate) fn new(seed: u64) -> Self {
        Self(scramble(seed))
    }

    /// The same for the same note, and another for a note at another time or pitch, or for another
    /// seed.
    pub(crate) fn of(note: &Note, seed: u64) -> Self {
        let pitch = scramble(note.pitch.to_bits() ^ scramble(seed));
        Self::new(pitch ^ u64::from(note.start.unsigned_abs()))
    }

    /// The next number, from -1 to 1.
    pub(crate) fn next(&mut self) -> f64 {
        let next = self.at(0);
        self.0 = self.0.wrapping_add(STEP);
        next
    }

    /// The next number, from 0 to 1.
    pub(crate) fn part(&mut self) -> f64 {
        f64::midpoint(1.0, self.next())
    }

    /// The number that comes after this many others, from -1 to 1.
    pub(crate) fn at(&self, others: u64) -> f64 {
        let steps = others.wrapping_add(1).wrapping_mul(STEP);
        #[expect(
            clippy::cast_precision_loss,
            reason = "as many bits are left as a number can hold"
        )]
        let bits = (scramble(self.0.wrapping_add(steps)) >> 11) as f64;
        bits / 4_503_599_627_370_496.0 - 1.0
    }

    /// Makes others that have nothing to do with these.
    pub(crate) fn split(&mut self) -> Self {
        self.0 = self.0.wrapping_add(STEP);
        Self::new(self.0)
    }
}

/// Turns a number into one that has nothing to do with it.
fn scramble(number: u64) -> u64 {
    let number = (number ^ (number >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    let number = (number ^ (number >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    number ^ (number >> 31)
}
