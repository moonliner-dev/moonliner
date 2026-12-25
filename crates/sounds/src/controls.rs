//! Knobs that several sounds have in common.
//!
//! They are read in one place, so that the same knob has the same name and does the same thing
//! everywhere.

mod dial;
mod envelope;
mod movement;
mod pace;
mod phrase;
mod seed;
mod sweep;
mod velocity;

pub(crate) use dial::{Dial, GLIDE, HIGHEST, LOWEST, Range, SHARPEN, TURN};
pub(crate) use envelope::Envelope;
pub use envelope::UsualEnvelope;
pub(crate) use movement::Movement;
pub(crate) use pace::Pace;
pub(crate) use phrase::{Mode, Phrase, PhraseBlock, Phrasing, Silent, next_start};
pub(crate) use seed::seed;
pub(crate) use sweep::Sweep;
pub(crate) use velocity::VelocityToLevel;

/// The name of a setting of a part, such as `lfo1RateHz`. The settings of a whole sound have no
/// part in front.
pub(crate) fn named(part: &str, name: &str) -> String {
    let (first, rest) = name.split_at(1);
    if part.is_empty() {
        first.to_lowercase() + rest
    } else {
        format!("{part}{}{rest}", first.to_uppercase())
    }
}
