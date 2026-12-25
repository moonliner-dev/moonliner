//! Sound that goes round and round.

/// The most seconds that an effect is waited for after the last sound has gone in.
pub(crate) const LONGEST_TAIL: f64 = 30.0;

/// Seconds until the last repeat that is less than 60 dB quieter than the sound itself. There
/// are `seconds` from one repeat to the next. The first is `first` times as loud as the sound,
/// and each of the others is `kept` times as loud as the one before.
pub(crate) fn until_quiet(seconds: f64, first: f64, kept: f64) -> f64 {
    let more = libm::log(0.001 / first) / libm::log(kept);
    (seconds * (1.0 + libm::floor(more))).min(LONGEST_TAIL)
}
