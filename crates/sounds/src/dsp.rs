//! Maths that instruments and effects share.

mod blocks;
mod decibels;
mod drive;
mod dry_wet;
mod envelope_curve;
mod feedback;
mod fixed_delay;
mod follower;
mod lag;
mod lagrange;
mod line;
mod memo;
mod one_pole;
mod oversampling;
mod pitch;
mod random;
mod silence;
mod sinc;
mod state_variable;
mod stereo;

pub(crate) use blocks::{BLOCK_TIME, Blocks};
pub(crate) use decibels::gain;
pub(crate) use drive::{Drive, pressed};
pub(crate) use dry_wet::{blend, crossfade};
pub(crate) use envelope_curve::EnvelopeCurve;
pub(crate) use feedback::{LONGEST_TAIL, until_quiet};
pub(crate) use fixed_delay::FixedDelay;
pub(crate) use follower::Follower;
pub(crate) use lag::Lag;
pub(crate) use lagrange::Lagrange;
pub(crate) use line::{Line, Tap};
pub(crate) use memo::Memo;
pub(crate) use one_pole::{OnePole, open_to, openness, warp};
pub(crate) use oversampling::{
    Decimator, FAST_BLOCK, FAST_RATE, Oversampler, TIMES, Upsampler, slower,
};
pub(crate) use pitch::{MIDDLE_C, hertz, octaves, ratio};
pub(crate) use random::Random;
pub(crate) use silence::or_silence;
pub(crate) use sinc::windowed_sinc;
pub(crate) use state_variable::{FIRST_Q, FLAT_Q, FilterShape, LONGEST_FILTER_TAIL, StateVariable};
pub(crate) use stereo::{Pan, level, widen};

/// The whole part of a number that isn't negative.
pub(crate) fn whole(number: f64) -> usize {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "it is not negative and fits in memory"
    )]
    {
        number as usize
    }
}
