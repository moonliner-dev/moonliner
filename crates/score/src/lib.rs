//! The score format.
//!
//! A score is a JSON file that holds a whole song. Song code writes it and the engine
//! plays it, so this crate is the only place where the format is defined.
//!
//! ```
//! use moonliner_score::Score;
//!
//! let score: Score = serde_json::from_str(
//!     r#"{
//!         "version": 0,
//!         "title": "One note",
//!         "length": 3840,
//!         "tempo": [{ "at": 0, "bpm": 120 }],
//!         "meter": [{ "at": 0, "beats": 4, "unit": 4 }],
//!         "sections": [],
//!         "tracks": [{
//!             "id": "piano",
//!             "instrument": "piano/grand@1",
//!             "gainDb": 0,
//!             "pan": 0,
//!             "notes": [{ "at": 960, "length": 960, "pitch": 60, "velocity": 0.8 }]
//!         }]
//!     }"#,
//! )?;
//!
//! assert_eq!(score.tracks[0].notes[0].pitch, 60.0);
//! # Ok::<(), serde_json::Error>(())
//! ```

mod model;

pub use model::{Meter, Note, Score, Section, Tempo, Tick, Track};
