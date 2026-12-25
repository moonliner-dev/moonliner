//! Filters that take away a part of the sound.

use moonliner_engine::{Block, Effect, Settings, Time, samples};

use crate::{
    controls::{Dial, HIGHEST, LOWEST, SHARPEN},
    dsp::{FIRST_Q, FLAT_Q, FilterShape, LONGEST_FILTER_TAIL, StateVariable},
};

/// Takes away what is above, below, around or far from the cutoff.
pub(crate) struct Filter {
    shape: FilterShape,
    cutoff: Dial,
    q: Dial,
    /// The first half of a steep filter.
    first: Option<StateVariable>,
    last: StateVariable,
}

impl Filter {
    pub(crate) fn low_pass(settings: &mut Settings<'_>) -> Self {
        let about = "Where the highs start to disappear. A low cutoff sounds dark and far away, \
                     and one that rises slowly opens the sound up.";
        let cutoff = Dial::ratio(settings, "cutoffHz", about, 1000.0, LOWEST..=HIGHEST);
        Self::pass(settings, FilterShape::LowPass, cutoff)
    }

    pub(crate) fn high_pass(settings: &mut Settings<'_>) -> Self {
        let about = "Where the lows start to disappear. 30 takes away only rumble, 150 makes \
                     room for a bass, and from 500 up the sound gets thin.";
        let cutoff = Dial::ratio(settings, "cutoffHz", about, 30.0, LOWEST..=HIGHEST);
        Self::pass(settings, FilterShape::HighPass, cutoff)
    }

    pub(crate) fn band_pass(settings: &mut Settings<'_>) -> Self {
        let about = "The middle of what is left of the sound.";
        Self::band(settings, FilterShape::BandPass, about)
    }

    pub(crate) fn notch(settings: &mut Settings<'_>) -> Self {
        let about = "The middle of the gap. If it moves, it sweeps through the sound like a \
                     phaser.";
        Self::band(settings, FilterShape::Notch, about)
    }

    fn pass(settings: &mut Settings<'_>, shape: FilterShape, cutoff: Dial) -> Self {
        let resonance = "How much the cutoff itself stands out, where 1 is as loud as it came \
                         in. 0.707 is neutral, and from about 4 up the cutoff whistles.";
        let slope = "How much quieter the sound gets with each octave beyond the cutoff. \"24dB\" \
                     cuts more clearly.";
        let is_steep = settings.choice("slope", slope, &[("12dB", false), ("24dB", true)]);
        Self {
            shape,
            cutoff,
            q: Dial::ratio(settings, "resonance", resonance, FLAT_Q, 0.5..=20.0).slowly(SHARPEN),
            first: is_steep.then(StateVariable::new),
            last: StateVariable::new(),
        }
    }

    fn band(settings: &mut Settings<'_>, shape: FilterShape, cutoff: &str) -> Self {
        let q = "How narrow the band is. 1 is about an octave and a half, and 20 is little more \
                 than a single tone.";
        Self {
            shape,
            cutoff: Dial::ratio(settings, "cutoffHz", cutoff, 1000.0, LOWEST..=HIGHEST),
            q: Dial::ratio(settings, "q", q, 1.0, 0.1..=20.0).slowly(SHARPEN),
            first: None,
            last: StateVariable::new(),
        }
    }
}

impl Effect for Filter {
    fn process(&mut self, start: Time, audio: &mut Block, _: Option<&Block>) {
        let (cutoff, q) = (self.cutoff.values(start), self.q.values(start));
        for ((frame, hertz), mut q) in audio.iter_mut().zip(cutoff).zip(q) {
            if let Some(first) = &mut self.first {
                *frame = first.process(*frame, self.shape, hertz, FIRST_Q);
                q /= FIRST_Q;
            }
            *frame = self.last.process(*frame, self.shape, hertz, q);
        }
    }

    fn tail(&self) -> Time {
        let stretch = self.first.as_ref().map_or(1.0, |_| 1.0 / FIRST_Q);
        samples(
            StateVariable::tail_seconds(&self.cutoff.range(), &self.q.range(), stretch)
                .min(LONGEST_FILTER_TAIL),
        )
    }
}
