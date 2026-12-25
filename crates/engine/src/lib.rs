//! The engine: a score goes in and audio comes out.
//!
//! A [`Renderer`] plays a score a [`Block`] at a time. It takes instruments and effects
//! from a [`Library`], and has none of its own. Those that come with Moonliner are in
//! `moonliner-sounds`, and use the same traits as anybody else's: [`Instrument`] and
//! [`Effect`].
//!
//! One version of the engine gives exactly the same audio for the same score on every
//! 64-bit computer. The maths functions come from [`libm`] for that reason, because the
//! ones that an operating system provides differ slightly from each other.
//!
//! ```
//! use moonliner_engine::{
//!     Frame, Instrument, Library, Note, Recordings, Renderer, SAMPLE_RATE, Time, Voice,
//! };
//! use moonliner_score::ValidScore;
//!
//! /// Plays a square wave, like an old game console.
//! struct Square;
//!
//! struct SquareVoice {
//!     note: Note,
//!     /// How often the wave has gone up and down.
//!     turns: f64,
//! }
//!
//! impl Instrument for Square {
//!     fn play(&self, notes: &[Note], index: usize) -> Box<dyn Voice> {
//!         Box::new(SquareVoice { note: notes[index].clone(), turns: 0.0 })
//!     }
//! }
//!
//! impl Voice for SquareVoice {
//!     fn process(&mut self, start: Time, out: &mut [Frame]) {
//!         for (frame, hertz) in out.iter_mut().zip(self.note.frequency.values(start)) {
//!             let wave = if self.turns.fract() < 0.5 { 0.2 } else { -0.2 };
//!             *frame = [wave * self.note.velocity; 2];
//!             self.turns += hertz / f64::from(SAMPLE_RATE);
//!         }
//!     }
//! }
//!
//! let mut library = Library::default();
//! library.add_instrument("owner/square", "Plays a square wave.", |_| Square);
//!
//! let score = ValidScore::from_json(
//!     r#"{
//!         "version": 1,
//!         "title": "One second of A",
//!         "length": 1920,
//!         "tempo": 120,
//!         "meter": [{ "at": 0, "beats": 4, "unit": 4 }],
//!         "tracks": [{
//!             "id": "lead",
//!             "instrument": { "name": "owner/square" },
//!             "notes": [{ "at": 0, "length": 1920, "pitch": 69, "velocity": 0.8 }]
//!         }]
//!     }"#,
//! )?;
//! let renderer = Renderer::new(&score, &library, &Recordings::new())?;
//! let audio: Vec<Frame> = renderer.flatten().collect();
//! assert_eq!(audio.len(), SAMPLE_RATE as usize);
//! # Ok::<(), moonliner_score::ScoreError>(())
//! ```

mod audio;
mod builder;
mod clip;
mod control;
mod description;
mod ending;
mod library;
mod renderer;
mod settings;
mod sound;
mod strip;

pub use audio::{BLOCK, Block, Frame, SAMPLE_RATE, SILENCE, Time, samples};
pub use control::Control;
pub use description::{Description, Moves, SettingDescription, Values};
pub use ending::Ending;
pub use library::{Library, Recording, Recordings};
pub use renderer::Renderer;
pub use settings::Settings;
pub use sound::{Effect, Instrument, Note, Voice};
