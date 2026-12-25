//! The sound of a cymbal, before it fades.

use moonliner_engine::{BLOCK, Frame, Settings, Time};

use super::{Hiss, Hit, Metal};
use crate::{
    controls::{Dial, HIGHEST},
    dsp::{FAST_RATE, FIRST_Q, FLAT_Q, FilterShape, OnePole, StateVariable, slower},
};

/// Where the highest highs start to get softer, where 1 is the lowest frequency that is left.
const SOFTER: f64 = 1.5;

/// How loud each of the two is on average before that.
const LEVEL: f64 = 0.4;

/// Seconds that the metal takes to get to its full level. The filters would otherwise hear six
/// waves that start in the middle, which clicks.
const RISE: f64 = 0.0005;

/// How far the noise is above the lowest frequency, and how narrow it is.
const NOISE: f64 = 1.3;
const Q: f64 = 0.5;

/// How much louder the noise is made, because the filters take a part of it away.
const LOUDER: f64 = 2.0;

/// How much higher the metal is tuned on the right if the cymbal is as wide as it can be.
const DETUNE: f64 = 0.006;

/// The knobs of a shimmer.
pub(super) struct ShimmerKnobs {
    tune: Dial,
    noise: Dial,
    low_cut: Dial,
    is_steep: bool,
}

/// Metal and noise, of which only the highs are left.
pub(super) struct Shimmer {
    tune: Dial,
    noise: Dial,
    low_cut: Dial,
    metal: [Metal; 2],
    /// How far the metal is on the way to its full level.
    risen: f64,
    hiss: Hiss,
    /// Whether what is below falls by 24 dB per octave and not by 12.
    is_steep: bool,
    highs: [StateVariable; 2],
    top: OnePole<2>,
}

/// The knobs at one sample.
#[derive(Clone, Copy)]
pub(super) struct ShimmerValues {
    /// The pitch of the metal in hertz.
    pub(super) hertz: f64,
    noise: f64,
    edge: f64,
}

impl ShimmerKnobs {
    pub(super) fn new(
        settings: &mut Settings<'_>,
        noise: f64,
        low_cut: f64,
        is_steep: bool,
    ) -> Self {
        Self {
            tune: Dial::ratio(
                settings,
                "tuneHz",
                "The pitch of the metal, which is the lowest of its six tones. 210 is the dense \
                 metal of an 808, and from 500 up it sounds like small bells.",
                210.0,
                60.0..=2000.0,
            ),
            noise: Dial::new(
                settings,
                "noise",
                "How much of it is noise and not metal. 0 sounds electronic like an 808, 0.5 like \
                 a real cymbal, and 1 is only hiss.",
                noise,
                0.0..=1.0,
            ),
            low_cut: Dial::ratio(
                settings,
                "lowCutHz",
                "Takes away what is below this, which leaves only the shimmer. 3000 is thick and \
                 full, 7000 clean, and 11000 only air.",
                low_cut,
                500.0..=16_000.0,
            ),
            is_steep,
        }
    }

    pub(super) fn start(&self, hit: &mut Hit) -> Shimmer {
        Shimmer {
            tune: self.tune.clone(),
            noise: self.noise.clone(),
            low_cut: self.low_cut.clone(),
            metal: [0, 1].map(|_| Metal::new(&mut hit.random)),
            risen: 0.0,
            hiss: Hiss::new(hit.random.split()),
            is_steep: self.is_steep,
            highs: [StateVariable::new(), StateVariable::new()],
            top: OnePole::new(),
        }
    }
}

impl Shimmer {
    /// The knobs in the next block, for a cymbal that is hit at a pitch.
    pub(super) fn values(&mut self, start: Time, higher: &[f64; BLOCK]) -> [ShimmerValues; BLOCK] {
        let (hertz, noises) = (self.tune.values(start), self.noise.values(start));
        let edges = self.low_cut.values(start);
        std::array::from_fn(|i| ShimmerValues {
            hertz: hertz[i] * higher[i],
            noise: noises[i],
            edge: (edges[i] * higher[i]).min(HIGHEST),
        })
    }

    /// The metal alone, for each speaker.
    pub(super) fn metal(&mut self, hertz: f64, width: f64) -> Frame {
        self.risen = (self.risen + 1.0 / (RISE * FAST_RATE)).min(1.0);
        let [left, right] = &mut self.metal;
        let sample = left.next(hertz) * self.risen;
        if width > 0.0 {
            let detuned = hertz * (1.0 + DETUNE * width);
            [sample, right.next(detuned) * self.risen]
        } else {
            [sample; 2]
        }
    }

    /// Adds noise to the metal, and takes the lows away from both.
    pub(super) fn next(&mut self, metal: Frame, values: ShimmerValues, width: f64) -> Frame {
        let ShimmerValues { hertz, noise, edge } = values;
        let loud = LEVEL * (1.0 - noise).sqrt() / Metal::level_above(hertz, edge);
        let hiss = self.hiss.next(NOISE * edge, Q, width);
        let louder = LOUDER * noise.sqrt();
        let mut both = [0, 1].map(|side| metal[side] * loud + hiss[side] * louder);
        let [first, second] = &mut self.highs;
        let mut q = FLAT_Q;
        if self.is_steep {
            both = first.process(both, FilterShape::HighPass, slower(edge), FIRST_Q);
            q /= FIRST_Q;
        }
        both = second.process(both, FilterShape::HighPass, slower(edge), q);
        self.top.below(both, slower(SOFTER * edge))
    }
}
