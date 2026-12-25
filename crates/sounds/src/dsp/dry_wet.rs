//! Hearing an effect next to the sound that went in.

use moonliner_engine::Frame;

/// Adds the effect to the sound that went in, which stays as loud as it is up to an amount of
/// a half. From there on it gets quieter, and at 1 only the effect is left.
///
/// This suits an effect that comes on top of a sound, such as an echo. [`crossfade`] would make the
/// sound itself quieter with every bit that is added.
pub(crate) fn blend(dry: Frame, wet: Frame, amount: f64) -> Frame {
    let (dry_gain, wet_gain) = ((2.0 - 2.0 * amount).min(1.0), (2.0 * amount).min(1.0));
    [0, 1].map(|side| dry[side] * dry_gain + wet[side] * wet_gain)
}

/// Goes from the sound that went in, at 0, to the sound of the effect alone, at 1.
pub(crate) fn crossfade(dry: Frame, wet: Frame, amount: f64) -> Frame {
    [0, 1].map(|side| dry[side] * (1.0 - amount) + wet[side] * amount)
}
