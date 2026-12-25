//! The meters: audio goes in and a few numbers that describe it come out.
//!
//! An agent that writes a song can't hear it. These numbers tell it what a listener
//! would notice.
//!
//! Audio is a slice of frames at 48 kHz. Each frame has a sample for the left speaker and
//! one for the right, where 1 is full level. The same audio always gives exactly the same
//! numbers, on every computer.
//!
//! ```
//! use moonliner_meters::{loudness, true_peak};
//!
//! let square_wave: Vec<[f32; 2]> = (0..48_000)
//!     .map(|i| if i % 100 < 50 { [0.1, 0.1] } else { [-0.1, -0.1] })
//!     .collect();
//!
//! let integrated = loudness(&square_wave).integrated.expect("it is loud enough");
//! assert!((-18.0..-16.0).contains(&integrated));
//! assert!(true_peak(&square_wave) > -20.0);
//! ```

mod hearing;
mod loudness;
mod mono;
mod spectrum;
mod tone;
mod true_peak;

pub use hearing::{Ear, Excitation, PLACES};
pub use loudness::{Energy, Loudness, loudness, lufs};
pub use mono::mono_loss;
pub use tone::{BANDS, Band, tone};
pub use true_peak::true_peak;

/// Audio samples in one second.
const SAMPLE_RATE: u16 = 48_000;
