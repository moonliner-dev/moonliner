//! The instruments and effects that come with Moonliner.
//!
//! They use nothing of the [engine](moonliner_engine) that isn't open to everybody, so they
//! also show how to make your own.

mod instruments;

use moonliner_engine::Library;

/// A library with everything that comes with Moonliner. Your own instruments and effects can
/// be added to it.
#[must_use]
pub fn library() -> Library {
    let mut library = Library::default();
    library.add_instrument(
        "tone",
        "Plays a plain sine wave, which has no overtones.",
        instruments::Tone::new,
    );
    library
}
