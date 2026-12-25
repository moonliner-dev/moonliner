//! Sound that goes round and round.

use super::UNTIL_SILENT;

/// Seconds until the last repeat that can still be heard. There are `seconds` from one repeat to
/// the next. The first is `first` times as loud as the sound, and each of the others is `kept`
/// times as loud as the one before.
pub(crate) fn until_quiet(seconds: f64, first: f64, kept: f64) -> f64 {
    let more = (UNTIL_SILENT + libm::log(first)) / -libm::log(kept);
    seconds * (1.0 + libm::floor(more))
}
