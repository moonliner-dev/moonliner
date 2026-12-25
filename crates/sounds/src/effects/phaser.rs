//! The phaser.
//!
//! This is a chain of allpass filters, as in J. O. Smith, [*An allpass approach to digital
//! phasing and flanging*](https://ccrma.stanford.edu/realsimple/DelayVar/Phasing_First_Order_Allpass_Filters.html).

use std::f64::consts::TAU;

use moonliner_engine::{Block, Effect, Frame, Settings, Time, samples};

use crate::{
    controls::{Dial, Movement},
    dsp::{LONGEST_TAIL, OnePole, crossfade, openness},
};

/// Plays the sound a second time, with its waves turned back by more and more towards the
/// highs. Where they are upside down, the two sounds take each other away.
pub(crate) struct Phaser {
    /// Where each stage turns a wave by a quarter, in the middle of the movement.
    center: Dial,
    depth: Dial,
    feedback: Dial,
    mix: Dial,
    movement: Movement,
    /// Every two of these make a gap.
    stages: Vec<OnePole<2>>,
}

impl Phaser {
    pub(crate) fn new(settings: &mut Settings<'_>) -> Self {
        let stages: u8 = settings.choice(
            "stages",
            "How many gaps the sound gets: one for every two stages. \"4\" is the classic \
             swirl, and more sounds richer and more like a machine.",
            &[("4", 4), ("6", 6), ("8", 8), ("12", 12)],
        );
        Self {
            movement: Movement::new(settings, 0.4, 7680.0, 0.25),
            center: Dial::ratio(
                settings,
                "centerHz",
                "The middle of the range that the gaps move through. Low is dark and deep, and \
                 high is airy.",
                800.0,
                100.0..=5000.0,
            ),
            depth: Dial::new(
                settings,
                "depthOctaves",
                "How far the gaps go up and down from the center. At 0 they stand still, and at \
                 3 they sweep through almost all of the sound.",
                1.5,
                0.0..=3.0,
            ),
            feedback: Dial::new(
                settings,
                "feedback",
                "How sharply the sweep stands out. At 0 it is soft, and near the top it whistles \
                 and lifts the bass.",
                0.3,
                0.0..=0.95,
            ),
            mix: Dial::new(
                settings,
                "mix",
                "How much of the second sound is heard. The gaps are the deepest at 0.5, because \
                 the two sounds need each other.",
                0.5,
                0.0..=1.0,
            ),
            stages: (0..stages).map(|_| OnePole::new()).collect(),
        }
    }

    /// Sends a frame through all stages. What comes out also goes in again right away.
    fn turn(&mut self, frame: Frame, feedback: f64, openness: Frame) -> Frame {
        // Each stage adds a part of what goes in to what it remembers. All of them together
        // then do so too, which tells what will come out before it is known what goes in.
        let mut part = [1.0; 2];
        let mut rest = [0.0; 2];
        for stage in &self.stages {
            let held = stage.held();
            for side in 0..2 {
                let turn = 2.0 * openness[side] - 1.0;
                part[side] *= turn;
                rest[side] = rest[side] * turn + 2.0 * (1.0 - openness[side]) * held[side];
            }
        }
        let mut turned = [0, 1]
            .map(|side| (frame[side] + feedback * rest[side]) / (1.0 - feedback * part[side]));
        for stage in &mut self.stages {
            let below = stage.below_each(turned, openness);
            turned = [0, 1].map(|side| 2.0 * below[side] - turned[side]);
        }
        turned
    }
}

impl Effect for Phaser {
    fn process(&mut self, start: Time, audio: &mut Block, _: Option<&Block>) {
        let (centers, depths) = (self.center.values(start), self.depth.values(start));
        let (feedbacks, mixes) = (self.feedback.values(start), self.mix.values(start));
        let waves = self.movement.values(start);
        for (i, frame) in audio.iter_mut().enumerate() {
            let openness = waves[i].map(|wave| {
                let hertz = centers[i] * libm::exp2(depths[i] * wave);
                // Stays below half the sample rate.
                openness(hertz.min(20_000.0))
            });
            let wet = self.turn(*frame, feedbacks[i], openness);
            *frame = crossfade(*frame, wet, mixes[i]);
        }
    }

    /// Until the bass is 60 dB quieter, which goes on for the longest.
    fn tail(&self) -> Time {
        let stages: f64 = self.stages.iter().map(|_| 1.0).sum();
        let lowest = self.center.range().start() * libm::exp2(-self.depth.range().end());
        // Once the sound has gone through all stages, they fade together like a single filter
        // whose cutoff is lower by this.
        let once = libm::pow(*self.feedback.range().end(), 1.0 / stages);
        let slower = (1.0 - once) / (1.0 + once);
        let seconds = (2.5 * stages + libm::log(1000.0) / slower) / (TAU * lowest);
        samples(seconds.min(LONGEST_TAIL))
    }
}
