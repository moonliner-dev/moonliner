//! What the speakers share and what they don't.

use moonliner_engine::Frame;

/// The level of the louder speaker. Both are always turned down together, because the sound
/// would move to the other side otherwise.
pub(crate) fn level([left, right]: Frame) -> f64 {
    left.abs().max(right.abs())
}
