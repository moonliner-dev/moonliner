//! Maths that instruments and effects share.

mod decibels;
mod dry_wet;
mod fixed_delay;
mod follower;
mod lag;
mod memo;
mod pitch;
mod silence;
mod sinc;
mod state_variable;
mod stereo;

pub(crate) use decibels::gain;
pub(crate) use dry_wet::crossfade;
pub(crate) use fixed_delay::FixedDelay;
pub(crate) use follower::Follower;
pub(crate) use lag::Lag;
pub(crate) use memo::Memo;
pub(crate) use pitch::{octaves, ratio};
pub(crate) use silence::or_silence;
pub(crate) use sinc::windowed_sinc;
pub(crate) use state_variable::{FIRST_Q, FLAT_Q, FilterShape, LONGEST_FILTER_TAIL, StateVariable};
pub(crate) use stereo::level;
