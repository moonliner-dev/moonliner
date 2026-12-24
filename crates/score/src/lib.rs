//! The score format.
//!
//! A score is a JSON file that holds a whole song. Song code writes it and the engine
//! plays it, so this crate is the only place where the format is defined. The TypeScript
//! types are generated from it.
//!
//! ```
//! use moonliner_score::ValidScore;
//!
//! let error = ValidScore::from_json(
//!     r#"{
//!         "version": 0,
//!         "title": "Too fast",
//!         "length": 3840,
//!         "tempo": [{ "at": 0, "bpm": 1200 }],
//!         "meter": [{ "at": 0, "beats": 4, "unit": 4 }],
//!         "sections": [],
//!         "tracks": []
//!     }"#,
//! )
//! .unwrap_err();
//!
//! assert!(error.to_string().contains("tempo[0].bpm: is 1200, but must be from 20 to 400"));
//! ```

mod model;
mod problems;
mod timeline;
mod valid;

pub use model::{Meter, Note, Score, Section, Tempo, Tick, Track};
pub use problems::Problem;
pub use timeline::{Position, Timeline};
pub use valid::{ScoreError, ValidScore};

/// The version of the format that this crate reads and writes.
///
/// Version 0 may change without an upgrade path.
pub const VERSION: u32 = 0;

/// Ticks in one quarter note.
pub const TICKS_PER_QUARTER: Tick = 960;
