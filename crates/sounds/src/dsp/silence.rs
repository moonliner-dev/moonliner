//! Letting sound come to an end.

use std::f64::consts::LN_10;

/// How many decibels quieter a sound is when an effect no longer waits for it. A song ends at
/// -90 dB, and what comes after the effect can turn it up again, such as two volumes by 24 dB each.
const QUIETER: f64 = 138.0;

/// The same as a number of time constants. In each of them, what fades gets quieter by a factor
/// of e.
pub(crate) const UNTIL_SILENT: f64 = QUIETER * LN_10 / 20.0;

/// The number, or 0 if it is far too small to hear.
///
/// What an effect remembers fades by a ratio, so it would never get to 0. Computers need about a
/// hundred times as long for the tiny numbers just above it, which are called denormals, and every
/// pause in a song would take that long to render.
pub(crate) fn or_silence(value: f64) -> f64 {
    if value.abs() < 1e-30 { 0.0 } else { value }
}
