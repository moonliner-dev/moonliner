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
//!         "version": 1,
//!         "title": "Too fast",
//!         "length": 3840,
//!         "tempo": 1200,
//!         "meter": [{ "at": 0, "beats": 4, "unit": 4 }]
//!     }"#,
//! )
//! .unwrap_err();
//!
//! assert!(error.to_string().contains("tempo: is 1200, but must be from 20 to 400"));
//! ```

mod closest;
mod knob;
mod model;
mod number;
mod object;
mod problems;
mod routing;
mod timeline;
mod valid;

pub use knob::{Curve, Ease, Key, Knob, Setting};
pub use model::{
    AudioTrack, Bus, Channel, Clip, Effect, Instrument, MASTER, Marker, Master, Meter, Note,
    Recording, Score, Section, Send, Tick, Track,
};
/// How the fields of a format are read, with errors for people who don't write Rust. Use them with
/// `#[serde(deserialize_with = "…")]`, and [`objects`] for the types that have the fields.
pub mod read {
    pub use crate::number::{number, pitch, whole_number};
}

pub use problems::{NAME_RULE, Problem, Problems, is_name};
pub use routing::Source;
pub use timeline::{Position, Timeline};
pub use valid::{ScoreError, ValidScore};

/// The version of the format, which is the only one that this crate reads and writes. It
/// goes up whenever older scores no longer fit.
pub const VERSION: u32 = 1;

/// Ticks in one quarter note.
pub const TICKS_PER_QUARTER: Tick = 960;
