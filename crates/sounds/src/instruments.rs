//! Things that make sound from notes.

mod drums;
mod sampler;
mod synth;

pub(crate) use drums::Kick;
pub(crate) use sampler::Sampler;
pub use sampler::{Loop, Multisample, MultisampleError, Stops, Trigger, Zone};
pub(crate) use synth::Synth;
