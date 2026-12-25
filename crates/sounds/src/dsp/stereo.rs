//! What the speakers share and what they don't.

use std::{array::from_fn, f64::consts::SQRT_2};

use moonliner_engine::{BLOCK, Frame};

use super::{Follower, Memo};

/// The level of the louder speaker. Both are always turned down together, because the sound
/// would move to the other side otherwise.
pub(crate) fn level([left, right]: Frame) -> f64 {
    left.abs().max(right.abs())
}

/// Puts a sound somewhere between the left and the right.
#[derive(Clone)]
pub(crate) struct Pan {
    sides: Memo<f64, Frame>,
    /// The roots below get steep near the ends, and a sound that gets there would click.
    followers: [Follower; 2],
}

impl Pan {
    pub(crate) fn new() -> Self {
        let follower = Follower::new([0.0, SQRT_2], 0.002);
        Self {
            sides: Memo::new(),
            followers: [follower.clone(), follower],
        }
    }

    /// How loud a sound is on the left and on the right in a block, at these places from the left
    /// at -1 to the right at 1. The squares add up to 2, so that it keeps its power as it moves, as
    /// in a channel of the mixer. This is known as constant-power panning.
    pub(crate) fn sides(&mut self, places: &[f64; BLOCK]) -> [[f64; BLOCK]; 2] {
        let sides = |place: f64| [(1.0 - place).sqrt(), (1.0 + place).sqrt()];
        let frames = places.map(|place| self.sides.get(place, sides));
        let mut sides = [0, 1].map(|side| from_fn(|i| frames[i][side]));
        for (follower, side) in self.followers.iter_mut().zip(&mut sides) {
            follower.follow(side);
        }
        sides
    }
}

/// Makes the difference between the speakers this many times as large. At 0 both play the same.
/// What they share and what they don't are known as mid and side.
pub(crate) fn widen([left, right]: Frame, times: f64) -> Frame {
    let middle = f64::midpoint(left, right);
    let side = f64::midpoint(left, -right) * times;
    [middle + side, middle - side]
}
