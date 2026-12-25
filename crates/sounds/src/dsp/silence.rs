//! Letting sound come to an end.

/// The number, or 0 if it is far too small to hear.
///
/// What an effect remembers fades by a ratio, so it would never get to 0. Computers need about a
/// hundred times as long for the tiny numbers just above it, which are called denormals, and every
/// pause in a song would take that long to render.
pub(crate) fn or_silence(value: f64) -> f64 {
    if value.abs() < 1e-30 { 0.0 } else { value }
}
