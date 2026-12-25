//! What a rendered score sounds like, measured from the audio alone.
//!
//! The instruments and effects in `stand_ins` are written here, outside the engine, in the
//! same way as anybody else would.

#![expect(
    clippy::float_cmp,
    reason = "the engine promises exact samples, so many of them are compared exactly"
)]

mod clips;
mod descriptions;
mod endings;
mod knobs;
mod mixer;
mod notes;
mod problems;
mod same_audio;
mod stand_ins;
mod studio;
