//! Knobs that several sounds have in common.
//!
//! They are read in one place, so that the same knob has the same name and does the same thing
//! everywhere.

mod dial;
mod movement;
mod pace;
mod sweep;

pub(crate) use dial::{Dial, GLIDE, HIGHEST, LOWEST, SHARPEN};
pub(crate) use movement::Movement;
pub(crate) use pace::Pace;
pub(crate) use sweep::Sweep;
