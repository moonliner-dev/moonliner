//! Chance that is the same in every render.

use moonliner_engine::Settings;

/// Reads the number that makes the chance of a sound another one.
pub(crate) fn seed(settings: &mut Settings<'_>) -> u64 {
    let seed = settings.fixed(
        "seed",
        "Any whole number. Another one gives the sound other chances, so that the same notes on \
         two tracks don't sound exactly the same.",
        0.0,
        0.0..=9999.0,
    );
    // Every number in the range has bits of its own.
    libm::round(seed).to_bits()
}
