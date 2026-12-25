//! The sound of early samplers and game consoles.

use moonliner_engine::{Block, Control, Effect, Frame, SAMPLE_RATE, Settings, Time};

use crate::{controls::Dial, dsp::crossfade};

/// Rounds the sound to a few levels, and takes few samples of it.
///
/// Everything that others do against false tones, which are known as aliasing, is left out here.
/// They are what makes the sound.
pub(crate) struct Bitcrusher {
    bits: Dial,
    sample_rate: Control,
    mix: Dial,
    /// The last frame that was taken.
    held: Frame,
    /// How far it is to the next frame that is taken, where each sample goes as far as the
    /// rate says. There is none before the first block.
    until_next: Option<f64>,
}

impl Bitcrusher {
    pub(crate) fn new(settings: &mut Settings<'_>) -> Self {
        Self {
            bits: Dial::new(
                settings,
                "bits",
                "How finely the level is measured. At 8 there is a little grit, and below 4 the \
                 sound breaks up and quiet parts disappear.",
                8.0,
                1.0..=16.0,
            ),
            sample_rate: settings.ratio(
                "sampleRateHz",
                "How many samples there are in a second. The fewer, the duller the sound and the \
                 louder the tones that don't belong to it. 12000 is like an old sampler, and \
                 below 4000 it is like a broken toy.",
                12_000.0,
                100.0..=48_000.0,
            ),
            mix: Dial::new(
                settings,
                "mix",
                "How much of the result is crushed. Below 1 the clean sound is heard as well.",
                1.0,
                0.0..=1.0,
            ),
            held: [0.0; 2],
            until_next: None,
        }
    }
}

impl Effect for Bitcrusher {
    fn process(&mut self, start: Time, audio: &mut Block, _: Option<&Block>) {
        let rates = self.sample_rate.values(start);
        let (bits, mixes) = (self.bits.values(start), self.mix.values(start));
        let whole = f64::from(SAMPLE_RATE);
        // An effect can start before the song, and has to take a frame when the song starts.
        let mut until_next = self
            .until_next
            .unwrap_or_else(|| (-rates[0] * f64::from(start)).rem_euclid(whole));
        for (i, frame) in audio.iter_mut().enumerate() {
            // Rounding can leave a tiny part of the way.
            if until_next < 0.01 {
                self.held = *frame;
                until_next += whole;
            }
            until_next -= rates[i];
            // One bit less is half as many levels.
            let levels = libm::exp2(bits[i] - 1.0);
            let wet = self
                .held
                .map(|sample| libm::round(sample * levels) / levels);
            *frame = crossfade(*frame, wet, mixes[i]);
        }
        self.until_next = Some(until_next);
    }
}
