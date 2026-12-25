//! The chorus.

use moonliner_engine::{Block, Effect, Settings, Time, samples};

use crate::{
    controls::{Dial, Movement, Sweep},
    dsp::{Line, OnePole, blend},
};

/// Plays the sound a second time, slightly out of tune.
pub(crate) struct Chorus {
    sweep: Sweep,
    low_cut: Dial,
    mix: Dial,
    line: Line<2>,
    below: OnePole<2>,
}

impl Chorus {
    pub(crate) fn new(settings: &mut Settings<'_>) -> Self {
        let movement = Movement::new(settings, 0.6, 3840.0, 0.5);
        let delay = settings.number(
            "delaySeconds",
            "How late the second sound is. Around 0.01 both melt into one, and from about 0.03 \
             up the start of each note is heard twice.",
            0.012,
            0.005..=0.05,
        );
        let depth = settings.number(
            "depth",
            "How far out of tune the second sound gets. A little is warm, and a lot is seasick. \
             The faster it moves, the less it needs.",
            0.2,
            0.0..=1.0,
        );
        let sweep = Sweep::new(movement, delay, depth);
        Self {
            low_cut: Dial::ratio(
                settings,
                "lowCutHz",
                "Keeps the second sound out of everything below this, so that the bass stays \
                 firm. Lower it only for a sound without bass.",
                200.0,
                20.0..=2000.0,
            ),
            mix: Dial::new(
                settings,
                "mix",
                "How loud the second sound is. Up to 0.5 it is added to the sound that came in, \
                 which only then gets quieter. On a bus, set it to 1.",
                0.3,
                0.0..=1.0,
            ),
            line: sweep.line(),
            sweep,
            below: OnePole::new(),
        }
    }
}

impl Effect for Chorus {
    fn process(&mut self, start: Time, audio: &mut Block, _: Option<&Block>) {
        let ages = self.sweep.ages(start);
        let (low_cuts, mixes) = (self.low_cut.values(start), self.mix.values(start));
        for (i, frame) in audio.iter_mut().enumerate() {
            let late = self.line.read_each(ages[i]);
            self.line.write(*frame);
            let bass = self.below.below(late, low_cuts[i]);
            *frame = blend(*frame, [late[0] - bass[0], late[1] - bass[1]], mixes[i]);
        }
    }

    fn tail(&self) -> Time {
        samples(self.sweep.longest() + OnePole::<2>::tail_seconds(&self.low_cut.range()))
    }
}
