//! Maths that instruments and effects share.

mod decibels;
mod follower;
mod lag;
mod memo;
mod pitch;
mod silence;
mod state_variable;

pub(crate) use decibels::gain;
pub(crate) use follower::Follower;
pub(crate) use lag::Lag;
pub(crate) use memo::Memo;
pub(crate) use pitch::{octaves, ratio};
pub(crate) use silence::or_silence;
pub(crate) use state_variable::{FIRST_Q, FLAT_Q, FilterShape, LONGEST_FILTER_TAIL, StateVariable};
