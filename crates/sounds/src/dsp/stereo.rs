//! What the speakers share and what they don't.

use moonliner_engine::Frame;

/// The level of the louder speaker. Both are always turned down together, because the sound
/// would move to the other side otherwise.
pub(crate) fn level([left, right]: Frame) -> f64 {
    left.abs().max(right.abs())
}

/// Makes the difference between the speakers this many times as large. At 0 both play the same.
/// What they share and what they don't are known as mid and side.
pub(crate) fn widen([left, right]: Frame, times: f64) -> Frame {
    let middle = f64::midpoint(left, right);
    let side = f64::midpoint(left, -right) * times;
    [middle + side, middle - side]
}
