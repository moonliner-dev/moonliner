//! The flanger.

use moonliner_engine::{Block, Effect, Settings, Time, samples};

use crate::{
    controls::{Dial, Movement, Sweep},
    dsp::{Line, crossfade, or_silence, until_quiet},
};

/// Plays the sound a second time, so soon that the two take away some frequencies from each other.
/// This is known as a comb filter.
pub(crate) struct Flanger {
    sweep: Sweep,
    feedback: Dial,
    /// Whether what goes in again is turned upside down: 1 if it isn't, and -1 if it is.
    sign: f64,
    mix: Dial,
    line: Line<2>,
}

impl Flanger {
    pub(crate) fn new(settings: &mut Settings<'_>) -> Self {
        let movement = Movement::new(settings, 0.2, 15_360.0, 0.25);
        let delay = settings.number(
            "delaySeconds",
            "How late the second sound is in the middle of the movement. Short is bright and \
             like a jet, and long is hollow and like a pipe.",
            0.003,
            0.0005..=0.01,
        );
        let depth = settings.number(
            "depth",
            "How far the sound sweeps. At 0 it stands still and only sounds hollow, and at 1 it \
             sweeps all the way to the top.",
            0.9,
            0.0..=1.0,
        );
        let sweep = Sweep::new(movement, delay, depth);
        Self {
            feedback: Dial::new(
                settings,
                "feedback",
                "How sharply the sweep stands out. At 0 it is soft, and near the top it rings \
                 like metal.",
                0.5,
                0.0..=0.95,
            ),
            sign: settings.choice(
                "polarity",
                "Which tones ring. With \"negative\" the sound is thinner and more hollow, and \
                 with \"positive\" it is fuller.",
                &[("positive", 1.0), ("negative", -1.0)],
            ),
            mix: Dial::new(
                settings,
                "mix",
                "How much of the second sound is heard. The effect is the strongest at 0.5, \
                 because the two sounds need each other.",
                0.5,
                0.0..=1.0,
            ),
            line: sweep.line(),
            sweep,
        }
    }
}

impl Effect for Flanger {
    fn process(&mut self, start: Time, audio: &mut Block, _: Option<&Block>) {
        let ages = self.sweep.ages(start);
        let (feedbacks, mixes) = (self.feedback.values(start), self.mix.values(start));
        for (i, frame) in audio.iter_mut().enumerate() {
            let late = self.line.read_each(ages[i]);
            let again = late.map(|sample| sample * feedbacks[i] * self.sign);
            self.line
                .write([frame[0] + again[0], frame[1] + again[1]].map(or_silence));
            *frame = crossfade(*frame, late, mixes[i]);
        }
    }

    fn tail(&self) -> Time {
        let feedback = *self.feedback.range().end();
        samples(until_quiet(self.sweep.longest(), 1.0, feedback))
    }
}
