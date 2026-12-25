//! Drums.
//!
//! Each kind of drum is an instrument of its own, made of the same few parts: a tone that falls,
//! noise, metal, and the drive that glues them together.
//!
//! What a drum is hit with, such as how long it rings, is taken from the knobs when the note
//! starts, and the text of each of these knobs says so. All that shapes the sound while it rings
//! follows the knobs on every sample.

mod clap;
mod click;
mod cowbell;
mod cymbal;
mod dive;
mod drum;
mod fall;
mod hat;
mod hiss;
mod hit;
mod kick;
mod metal;
mod rim;
mod shaker;
mod shimmer;
mod sine;
mod snare;
mod tom;

use click::{Click, ClickKnobs};
use dive::Dive;
use drum::{Drum, DrumKind, DrumSound};
use fall::Fall;
use hiss::Hiss;
use hit::{Hit, Pitch, per_hit};
use metal::{Metal, Square};
use shimmer::{Shimmer, ShimmerKnobs};
use sine::Sine;

pub(crate) type Clap = Drum<clap::Clap>;
pub(crate) type Cowbell = Drum<cowbell::Cowbell>;
pub(crate) type Cymbal = Drum<cymbal::Cymbal>;
pub(crate) type Hat = Drum<hat::Hat>;
pub(crate) type Kick = Drum<kick::Kick>;
pub(crate) type Rim = Drum<rim::Rim>;
pub(crate) type Shaker = Drum<shaker::Shaker>;
pub(crate) type Snare = Drum<snare::Snare>;
pub(crate) type Tom = Drum<tom::Tom>;

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    #[test]
    fn gives_every_drum_a_number_of_its_own() {
        let numbers = [
            clap::Clap::NUMBER,
            cowbell::Cowbell::NUMBER,
            cymbal::Cymbal::NUMBER,
            hat::Hat::NUMBER,
            kick::Kick::NUMBER,
            rim::Rim::NUMBER,
            shaker::Shaker::NUMBER,
            snare::Snare::NUMBER,
            tom::Tom::NUMBER,
        ];
        assert_eq!(BTreeSet::from(numbers).len(), numbers.len());
    }
}
