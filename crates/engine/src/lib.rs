//! The engine: a score goes in and audio comes out.
//!
//! One version of the engine gives exactly the same audio for the same score on every
//! 64-bit computer. The maths functions come from [`libm`] for that reason, because the
//! ones that an operating system provides differ slightly from each other.
//!
//! For now every instrument is the same plain tone.
//!
//! ```
//! use moonliner_engine::{SAMPLE_RATE, render};
//! use moonliner_score::ValidScore;
//!
//! let score = ValidScore::from_json(
//!     r#"{
//!         "version": 0,
//!         "title": "One second of A",
//!         "length": 1920,
//!         "tempo": [{ "at": 0, "bpm": 120 }],
//!         "meter": [{ "at": 0, "beats": 4, "unit": 4 }],
//!         "sections": [],
//!         "tracks": [{
//!             "id": "lead",
//!             "instrument": "test/tone@1",
//!             "gainDb": 0,
//!             "pan": 0,
//!             "notes": [{ "at": 0, "length": 1920, "pitch": 69, "velocity": 0.8 }]
//!         }]
//!     }"#,
//! )?;
//!
//! let audio = render(&score);
//! assert!(audio.len() >= SAMPLE_RATE as usize);
//! # Ok::<(), moonliner_score::ScoreError>(())
//! ```

mod mix;
mod render;
mod tone;

pub use render::{Frame, SAMPLE_RATE, render};
