//! What comes out of the files of a song.

#![expect(
    clippy::float_cmp,
    reason = "the same input gives exactly the same samples, so some are compared exactly"
)]

mod playing;
mod times;
mod wav;
