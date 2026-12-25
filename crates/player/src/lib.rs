//! What is between the files of a song and the engine.
//!
//! The [engine](moonliner_engine) opens no files, and takes recordings as samples at its own rate.
//! [`read_wav`] turns the bytes of a WAV file into that, wherever they come from. A [`Player`] then
//! plays the song in pieces that a file or a speaker can take, and has the [`Report`] about it and
//! the [`Times`] of everything in it.
//!
//! [`Report`]: moonliner_report::Report

mod performance;
mod player;
mod resampling;
mod times;
mod wav;

pub use player::Player;
pub use times::{MarkerTime, SectionTimes, Times};
pub use wav::{WavError, read_wav};
