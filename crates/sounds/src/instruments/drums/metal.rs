//! The sound of metal.

use crate::dsp::{FAST_RATE, Random};

/// The pitches in hertz of the six oscillators of a TR-808, as they are in the public domain
/// recordings of one by M. Fischer. No two of them have an overtone in common.
const PITCHES: [f64; 6] = [210.2, 284.0, 345.4, 486.2, 558.5, 823.9];

/// The average of the pitches, where the lowest is 1.
const AVERAGE: f64 = 2.147;

/// Six square waves that don't fit together, which ring like metal.
///
/// The hi-hats and the cymbal of the TR-808 are made of them, and its cowbell of the last two. See
/// K. J. Werner, J. S. Abel and J. O. Smith, [*The TR-808 cymbal: a physically-informed,
/// circuit-bendable, digital
/// model*](https://artful-design.stanford.edu/papers/tr-808-cymbal-physically-informed-circuit-bendable-digital-model).
#[derive(Clone)]
pub(super) struct Metal([Square; 6]);

impl Metal {
    /// How much higher the second wave of a cowbell is than the first.
    pub(super) const COWBELL: f64 = PITCHES[5] / PITCHES[4];

    pub(super) fn new(random: &mut Random) -> Self {
        Self(PITCHES.map(|_| Square::new(random)))
    }

    /// The next sample at the higher rate. `hertz` is the pitch of the lowest wave.
    pub(super) fn next(&mut self, hertz: f64) -> f64 {
        let waves = self.0.iter_mut().zip(PITCHES);
        waves
            .map(|(wave, pitch)| wave.next(hertz * pitch / PITCHES[0]))
            .sum()
    }

    /// The average level of what is above a frequency.
    ///
    /// A square wave has a power of 8 / (π n)² in each odd harmonic n. Those above a frequency
    /// have about 4 / π² times the pitch over that frequency together.
    pub(super) fn level_above(hertz: f64, edge: f64) -> f64 {
        (6.0 * 0.405_284_734_569_351 * AVERAGE * hertz / edge).sqrt()
    }
}

/// A square wave.
///
/// The edges are rounded by a polynomial, so that hardly any overtones come back as other tones.
/// See V. Välimäki, J. Pekonen and J. Nam, [*Perceptually informed synthesis of bandlimited
/// classical waveforms using integrated polynomial
/// interpolation*](https://mac.kaist.ac.kr/pubs/ValimakiPeknenNam-jasa2012.pdf).
#[derive(Clone)]
pub(super) struct Square {
    /// How far it is on its way, from 0 to 1.
    turn: f64,
}

impl Square {
    /// The oscillators have been running all along, so each hit finds them somewhere else.
    pub(super) fn new(random: &mut Random) -> Self {
        Self {
            turn: random.part(),
        }
    }

    /// The next sample at the higher rate.
    pub(super) fn next(&mut self, hertz: f64) -> f64 {
        let step = hertz / FAST_RATE;
        let half_later = (self.turn + 0.5).fract();
        let square = if self.turn < 0.5 { 1.0 } else { -1.0 };
        let rounded = square + rounding(self.turn, step) - rounding(half_later, step);
        self.turn = (self.turn + step).fract();
        rounded
    }
}

/// What has to be added to a jump from -1 to 1 at the start of a turn. It changes one sample on
/// each side of it.
fn rounding(turn: f64, step: f64) -> f64 {
    if turn < step {
        let after = turn / step - 1.0;
        -after * after
    } else if turn > 1.0 - step {
        let before = (turn - 1.0) / step + 1.0;
        before * before
    } else {
        0.0
    }
}
