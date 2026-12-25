//! Drums.
//!
//! Each kind of drum is an instrument of its own, made of the same few parts: a tone that falls,
//! noise, metal, and the drive that glues them together.
//!
//! What a drum is hit with, such as how long it rings, is taken from the knobs when the note
//! starts, and the text of each of these knobs says so. All that shapes the sound while it rings
//! follows the knobs on every sample.

mod click;
mod dive;
mod drum;
mod fall;
mod hiss;
mod hit;
mod kick;
mod sine;

use click::{Click, ClickKnobs};
use dive::Dive;
use drum::{Drum, DrumKind, DrumSound};
use fall::Fall;
use hiss::Hiss;
use hit::{Hit, Pitch, per_hit};
use sine::Sine;

pub(crate) type Kick = Drum<kick::Kick>;
