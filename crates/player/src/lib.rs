//! What is between the files of a song and the engine.
//!
//! The [engine](moonliner_engine) opens no files, and takes recordings as samples at its own rate.
//! [`read_wav`] turns the bytes of a WAV file into that, wherever they come from.

mod resampling;
mod wav;

pub use wav::{WavError, read_wav};
