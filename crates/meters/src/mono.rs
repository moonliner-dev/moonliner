//! What is left of a sound on a single speaker.

use crate::loudness::Energy;

/// Samples that are measured at a time.
const PIECE: usize = 480;

/// How much quieter a sound gets when both sides are played by the same speaker, as on many
/// phones, in decibels. The result is `None` if there is no sound.
///
/// A sound that is the same on both sides loses nothing, and two that have nothing in common lose
/// 3 dB. Where one side is the other one upside down, nothing is left, and the loss is infinite.
#[must_use]
pub fn mono_loss(audio: &[[f32; 2]]) -> Option<f64> {
    let (mut both, mut middle) = (Energy::default(), Energy::default());
    let mut sums = [0.0; 2];
    for piece in audio.chunks(PIECE) {
        let played = piece.iter().map(|[left, right]| [(left + right) / 2.0; 2]);
        sums[0] += both.next(piece);
        sums[1] += middle.next(&played.collect::<Vec<_>>());
    }
    (sums[0] > 0.0).then(|| 10.0 * libm::log10(sums[0] / sums[1]))
}
