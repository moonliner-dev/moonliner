//! Sound without a pitch.

use std::f64::consts::TAU;

use moonliner_engine::{Frame, SAMPLE_RATE, Settings};

use super::{
    dial::RoutedDial,
    routing::{Source, Sources},
};
use crate::{
    controls::Dial,
    dsp::{Memo, Random, Upsampler},
};

/// What is below this many hertz makes noise dark, and what is above it makes it bright.
const MIDDLE: f64 = 1000.0;

/// Hisses like the wind. Each speaker has its own noise.
#[derive(Clone)]
pub(super) struct Noise {
    level: RoutedDial,
    color: Dial,
    weights: Memo<f64, [f64; 2]>,
    random: Random,
    /// How far the filter that makes the dark part goes towards each sample.
    openness: f64,
    /// The dark part, for each speaker.
    dark: Frame,
    /// Brings the noise to the higher rate. Noise that is made there has most of its power above
    /// what is heard, and a filter that is driven would hear that. There is none until it is
    /// needed.
    upsampler: Option<Upsampler>,
}

impl Noise {
    pub(super) fn new(settings: &mut Settings<'_>) -> Self {
        Self {
            level: RoutedDial::plain(
                settings,
                &Source::VELOCITY_AND_FREE,
                "noiseLevel",
                "How loud the noise is.",
                0.0,
                0.0..=1.0,
            ),
            color: Dial::new(
                settings,
                "noiseColor",
                "The colour of the noise, from dark at -1 to bright at 1. At 0 it is white, which \
                 has as much of every frequency. Only used if there is noise.",
                0.0,
                -1.0..=1.0,
            ),
            weights: Memo::new(),
            random: Random::new(0),
            openness: openness(),
            dark: [0.0; 2],
            upsampler: None,
        }
    }

    /// Gets ready for a note.
    pub(super) fn start(&mut self, random: &mut Random) {
        self.random = random.split();
    }

    /// Adds its sound to `out`, in which there are `times` samples for each one that is heard.
    pub(super) fn add_to(&mut self, out: &mut [Frame], sources: &mut Sources<'_>, times: u8) {
        if self.level.is_off() {
            return;
        }
        let colors = self.color.values(sources.phrase.start);
        let levels = self.level.values(sources);
        if times > 1 && self.upsampler.is_none() {
            // It has heard some noise before, so that the note doesn't start late.
            let mut upsampler = Upsampler::new();
            for _ in 0..Upsampler::LATENCY {
                upsampler.process(self.next(weights(colors[0])));
            }
            self.upsampler = Some(upsampler);
        }
        for (i, frames) in out.chunks_exact_mut(times.into()).enumerate() {
            let weights = self.weights.get(colors[i], weights);
            let noise = self.next(weights);
            let add = |frame: &mut Frame, noise: Frame| {
                *frame = [0, 1].map(|side| frame[side] + noise[side] * levels[i]);
            };
            match &mut self.upsampler {
                None => add(&mut frames[0], noise),
                Some(upsampler) => {
                    for (frame, noise) in frames.iter_mut().zip(upsampler.process(noise)) {
                        add(frame, noise);
                    }
                }
            }
        }
    }

    /// The next frame, with this much of the dark part and of the bright one.
    fn next(&mut self, weights: [f64; 2]) -> Frame {
        [0, 1].map(|side| {
            let noise = self.random.next();
            self.dark[side] += (noise - self.dark[side]) * self.openness;
            self.dark[side] * weights[0] + (noise - self.dark[side]) * weights[1]
        })
    }
}

/// How far a filter with a single pole at the middle goes towards each sample. See J. O. Smith,
/// [*Introduction to Digital
/// Filters*](https://ccrma.stanford.edu/~jos/filters/One_Pole.html).
fn openness() -> f64 {
    1.0 - libm::exp(-TAU * MIDDLE / f64::from(SAMPLE_RATE))
}

/// How much there is of the dark part and of the bright one. Every colour has the same power.
fn weights(color: f64) -> [f64; 2] {
    let [dark, bright] = [1.0 - color, 1.0 + color].map(|part| part.min(1.0));
    // The powers of both parts and of what they have in common, from the sums of what the filter
    // makes of a single sample.
    let open = openness();
    let shut = 1.0 - open;
    let power = dark * dark * open
        + 2.0 * bright * bright * shut * shut
        + 2.0 * dark * bright * open * shut;
    let louder = ((2.0 - open) / power).sqrt();
    [dark * louder, bright * louder]
}
