//! Making a sound louder than there is room for, which is known as saturation or soft clipping.

use std::mem;

use moonliner_engine::Frame;

use super::{Memo, decibels::gain};

/// Presses the loud parts of a sound together, which adds overtones and makes the quiet parts
/// louder. What is at full level stays there.
///
/// It takes the average of all that the curve does on the way from one sample to the next, which
/// leaves out most of the overtones that there is no room for. This is known as antiderivative
/// anti-aliasing. See J. D. Parker, V. Zavalishin and E. Le Bivic, [*Reducing the aliasing of
/// nonlinear waveshaping using continuous-time
/// convolution*](https://dafx.de/paper-archive/details/vem_XXF5qBbfiWOH2RVVAA).
#[derive(Clone)]
pub(crate) struct Drive {
    strength: Memo<f64, f64>,
    /// The last frame that went in.
    last: Frame,
}

impl Drive {
    pub(crate) fn new() -> Self {
        Self {
            strength: Memo::new(),
            last: [0.0; 2],
        }
    }

    /// How strongly a sound is pressed that is this many decibels louder than there is room for.
    pub(crate) fn strength(&mut self, db: f64) -> f64 {
        self.strength.get(db, |db| gain(db) - 1.0)
    }

    /// Presses the next frame. At a strength of 0 the curve is straight.
    pub(crate) fn press(&mut self, frame: Frame, strength: f64) -> Frame {
        let last = mem::replace(&mut self.last, frame);
        // The area below the curve is this root as well, up to a factor. The difference between
        // two areas over the way between them then leaves only sums.
        let root = |x: f64| root(x, strength);
        let full = root(1.0);
        [0, 1].map(|side| {
            let (from, to) = (last[side], frame[side]);
            (from + to) / (root(from) + root(to)) * full
        })
    }
}

/// The curve itself, which is straight for quiet sounds and never gets above 1 / `strength`.
pub(crate) fn pressed(x: f64, strength: f64) -> f64 {
    x / root(x, strength)
}

fn root(x: f64, strength: f64) -> f64 {
    (1.0 + strength * strength * x * x).sqrt()
}
