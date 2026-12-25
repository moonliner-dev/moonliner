//! Things that make sound from notes.

mod sampler;
mod synth;

pub(crate) use sampler::Sampler;
pub use sampler::{Loop, Multisample, MultisampleError, Stops, Trigger, Zone};
pub(crate) use synth::Synth;
