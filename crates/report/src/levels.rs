//! The level of each sound over time.

use std::f64::consts::TAU;

use moonliner_meters::Ear;

use crate::{
    ears::{Heard, Moment, Piece},
    summary::number,
};

/// Pieces in one step of the ear and in one window.
const STEP: usize = Ear::STEP / Piece::FRAMES;
const WINDOW: usize = Ear::WINDOW / Piece::FRAMES;

/// Powers that are weighed like loudness, for each piece of a song.
pub(crate) struct Levels {
    /// Each strip where it arrives at the master, and all of them together.
    pub(crate) strips: Vec<Vec<f64>>,
    pub(crate) sum: Vec<f64>,
    /// The sub and the bass of the finished mix.
    pub(crate) low_end: Vec<f64>,
}

impl Levels {
    pub(crate) fn new(heard: &Heard) -> Self {
        let power = |strip: usize| {
            move |moment: &Moment| {
                moment.sounds[strip]
                    .as_ref()
                    .map_or(0.0, |sound| sound.power)
            }
        };
        let strips = 0..heard.mixer.strips().len();
        Self {
            strips: strips
                .map(|strip| spread(heard, power(strip), |piece| piece.arrivals[strip]))
                .collect(),
            sum: spread(heard, |moment| moment.power, |piece| piece.sum),
            low_end: spread(heard, |moment| moment.low_end, |piece| piece.mix),
        }
    }
}

/// Shares out what the ear hears in each window among the pieces in it, by their energy. The ear
/// knows how much there is of each frequency, and the pieces when. Without this, a loud sound would
/// also count for a bar that starts right after it.
fn spread(
    heard: &Heard,
    power: impl Fn(&Moment) -> f64,
    energy: impl Fn(&Piece) -> f64,
) -> Vec<f64> {
    // The ear fades each window in and out. Without the pieces before the song, the first windows
    // are shorter.
    let fade = |piece: usize| {
        let fade = 1.0 - libm::cos(TAU * (number(piece) + 0.5) / number(WINDOW));
        fade * fade
    };
    let mut powers = vec![0.0; heard.pieces.len()];
    for (moment, end) in heard.moments.iter().zip((WINDOW / 2..).step_by(STEP)) {
        let window = end.saturating_sub(WINDOW)..end.min(powers.len());
        let weight = |piece: usize| energy(&heard.pieces[piece]) * fade(piece + WINDOW - end);
        let sum: f64 = window.clone().map(weight).sum();
        if sum > 0.0 {
            for piece in window {
                // The windows overlap, so that each piece is in several of them.
                powers[piece] += power(moment) * number(STEP) * weight(piece) / sum;
            }
        }
    }
    powers
}
