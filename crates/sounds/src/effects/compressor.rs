//! A compressor.
//!
//! It follows D. Giannoulis, M. Massberg and J. D. Reiss, [*Digital Dynamic Range Compressor
//! Design: A Tutorial and Analysis*](https://aes.org/publications/elibrary-page/?id=16354).
//! Of the designs there, it is the one that works in decibels all the way and has a smooth
//! decoupled detector.

use moonliner_engine::{Block, Control, Effect, Settings, Time};

use crate::{
    controls::Dial,
    dsp::{FLAT_Q, FilterShape, Lag, StateVariable, crossfade, gain, level},
};

/// Turns down what is loud. If it has a sidechain, it turns the sound down when that is loud.
pub(crate) struct Compressor {
    threshold_db: Dial,
    ratio: Dial,
    knee_db: Dial,
    attack: Control,
    release: Control,
    make_up: Dial,
    mix: Dial,
    sidechain_low_cut: Dial,
    /// Changes what the compressor hears, but not what comes out.
    high_pass: StateVariable,
    /// How many decibels to turn the sound down if only the release took time.
    peak: Lag,
    /// How many decibels the sound is turned down.
    reduction: Lag,
}

impl Compressor {
    pub(crate) fn new(settings: &mut Settings<'_>) -> Self {
        settings.sidechain();
        Self {
            threshold_db: Dial::new(
                settings,
                "thresholdDb",
                "How loud a sound has to be to be turned down, where 0 is full level. The lower \
                 this is, the more of the sound is evened out.",
                -18.0,
                -60.0..=0.0,
            ),
            ratio: Dial::ratio(
                settings,
                "ratio",
                "How firmly loud sound is held down. At 4, what is 4 dB over the threshold comes \
                 out 1 dB over it. 2 is gentle, and from 10 up it hardly gets any louder.",
                4.0,
                1.0..=100.0,
            ),
            knee_db: Dial::new(
                settings,
                "kneeDb",
                "How gradually this sets in around the threshold. 0 is sudden and easy to hear, \
                 and a wide knee is smooth.",
                6.0,
                0.0..=40.0,
            ),
            attack: settings.number(
                "attackSeconds",
                "How long it takes to turn the sound down. A slow attack lets the start of each \
                 hit through, which adds punch, and a fast one flattens it.",
                0.01,
                0.0..=1.0,
            ),
            release: settings.number(
                "releaseSeconds",
                "How long it takes to turn the sound up again. A short release is dense, and one \
                 that takes about a beat pumps.",
                0.1,
                0.001..=5.0,
            ),
            make_up: Dial::gain(
                settings,
                "makeUpDb",
                "Turns the compressed sound up, to make up for what it lost.",
                0.0,
                0.0..=40.0,
            ),
            mix: Dial::new(
                settings,
                "mix",
                "How much of the result is compressed. Below 1, the sound that came in is heard \
                 as well, which keeps the punch of drums.",
                1.0,
                0.0..=1.0,
            ),
            sidechain_low_cut: Dial::ratio(
                settings,
                "sidechainLowCutHz",
                "Makes the compressor deaf to what is below this, without taking it out of the \
                 sound. At about 120, a kick no longer makes everything else pump.",
                20.0,
                20.0..=2000.0,
            ),
            high_pass: StateVariable::new(),
            peak: Lag::at(0.0),
            reduction: Lag::at(0.0),
        }
    }
}

impl Effect for Compressor {
    fn process(&mut self, start: Time, audio: &mut Block, sidechain: Option<&Block>) {
        let heard = *sidechain.unwrap_or(audio);
        let threshold_db = self.threshold_db.values(start);
        let ratio = self.ratio.values(start);
        let knee_db = self.knee_db.values(start);
        let attack = self.attack.values(start);
        let release = self.release.values(start);
        let make_up = self.make_up.values(start);
        let amount = self.mix.values(start);
        let low_cuts = self.sidechain_low_cut.values(start);
        for (i, frame) in audio.iter_mut().enumerate() {
            let heard =
                self.high_pass
                    .process(heard[i], FilterShape::HighPass, low_cuts[i], FLAT_Q);
            let over = 20.0 * libm::log10(level(heard)) - threshold_db[i];
            let wanted = reduction(over, ratio[i], knee_db[i]);
            let peak = self.peak.down_towards(wanted, release[i]);
            let reduction = self.reduction.towards(peak, attack[i]);
            let compressed = make_up[i] * gain(-reduction);
            *frame = crossfade(*frame, frame.map(|sample| sample * compressed), amount[i]);
        }
    }
}

/// How many decibels to turn a sound down that is this far over the threshold. The knee is
/// the range around the threshold in which this sets in little by little.
fn reduction(over: f64, ratio: f64, knee: f64) -> f64 {
    let slope = 1.0 - 1.0 / ratio;
    let into_knee = over + knee / 2.0;
    if into_knee <= 0.0 {
        0.0
    } else if into_knee < knee {
        slope * into_knee * into_knee / (2.0 * knee)
    } else {
        slope * over
    }
}
