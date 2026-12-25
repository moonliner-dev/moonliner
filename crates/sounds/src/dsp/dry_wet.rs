//! Hearing an effect next to the sound that went in.

use moonliner_engine::Frame;

/// Goes from the sound that went in, at 0, to the sound of the effect alone, at 1.
pub(crate) fn crossfade(dry: Frame, wet: Frame, amount: f64) -> Frame {
    [0, 1].map(|side| dry[side] * (1.0 - amount) + wet[side] * amount)
}
