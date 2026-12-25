//! Making a sound darker.

use moonliner_engine::{Block, Settings, Time};

use crate::{
    controls::{Dial, HIGHEST, LOWEST},
    dsp::{FLAT_Q, FilterShape, StateVariable},
};

/// Takes away what is above its cutoff.
#[derive(Clone)]
pub(super) struct LowPass {
    cutoff: Dial,
    resonance: Dial,
    filter: StateVariable,
}

impl LowPass {
    pub(super) fn new(settings: &mut Settings<'_>) -> Self {
        Self {
            cutoff: Dial::ratio(
                settings,
                "cutoffHz",
                "Where the highs start to disappear. A low cutoff sounds dark and far away, and \
                 one that rises slowly opens the sound up. At 20000 for the whole song, nothing \
                 is changed.",
                HIGHEST,
                LOWEST..=HIGHEST,
            ),
            resonance: Dial::ratio(
                settings,
                "resonance",
                "How much the cutoff itself stands out, where 1 is as loud as it came in. 0.707 \
                 is neutral, and from about 4 up the cutoff whistles.",
                FLAT_Q,
                0.5..=20.0,
            ),
            filter: StateVariable::new(),
        }
    }

    /// Filters the block that starts at a time.
    pub(super) fn process(&mut self, start: Time, audio: &mut Block) {
        // The knob moves by ratio, which rounds the last digits.
        if *self.cutoff.range().start() > HIGHEST - 1e-6 {
            return;
        }
        let (cutoffs, resonances) = (self.cutoff.values(start), self.resonance.values(start));
        for ((frame, hertz), q) in audio.iter_mut().zip(cutoffs).zip(resonances) {
            *frame = self.filter.process(*frame, FilterShape::LowPass, hertz, q);
        }
    }
}
