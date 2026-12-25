//! The ears: what an agent reads instead of hearing its song.
//!
//! [`Ears`] listen to a song while it is rendered. Afterwards they write a [`Report`], which says
//! how loud each track is in each section, whether it can be told from the others, how the song
//! goes from bar to bar, and what is probably wrong. An agent reads it as text, and a program as
//! JSON. The same song always gets the same report, on every computer.
//!
//! Everything is measured from the sound, and nothing from a guess about what the notes are. The
//! engine plays each of them exactly where the score has it.
//!
//! ```
//! use moonliner_engine::{Recordings, Renderer};
//! use moonliner_report::{Ears, Problem};
//! use moonliner_score::ValidScore;
//!
//! let score = ValidScore::from_json(
//!     r#"{
//!         "version": 1,
//!         "title": "A lead that nobody hears",
//!         "length": 3840,
//!         "tempo": 120,
//!         "meter": [{ "at": 0, "beats": 4, "unit": 4 }],
//!         "tracks": [{
//!             "id": "lead",
//!             "instrument": { "name": "synth" },
//!             "notes": [{ "at": 0, "length": 3840, "pitch": 69, "velocity": 0.8 }],
//!             "channel": { "gainDb": -96 }
//!         }]
//!     }"#,
//! )?;
//! let library = moonliner_sounds::library();
//! let mut renderer = Renderer::new(&score, &library, &Recordings::new())?;
//!
//! let mut ears = Ears::new(&score, &library, &Recordings::new())?;
//! let mut audio = Vec::new();
//! while let Some(block) = renderer.next() {
//!     ears.hear(&renderer, &block);
//!     audio.extend(block);
//! }
//! let report = ears.report();
//!
//! assert_eq!(report.remarks[0].problem, Problem::Silent);
//! println!("{report}");
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

mod ducking;
mod ears;
mod intent;
mod levels;
mod master;
mod mixer;
mod places;
mod remarks;
mod replay;
mod report;
mod summary;
mod text;

pub use ears::Ears;
pub use remarks::{Problem, Remark};
pub use report::{
    Bar, Clearance, Kind, Loudest, Part, Place, Pressed, Report, Section, Share, Song, Track,
};
