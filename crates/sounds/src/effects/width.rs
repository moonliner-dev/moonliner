//! How wide a sound is.

use moonliner_engine::{Block, Effect, Settings, Time, samples};

use crate::{
    controls::Dial,
    dsp::{OnePole, widen},
};

/// Moves the speakers closer together or further apart, and keeps the bass in the middle.
pub(crate) struct Width {
    /// How many times as large the difference between the speakers gets.
    times: Dial,
    bass: Dial,
    below: OnePole<1>,
}

impl Width {
    pub(crate) fn new(settings: &mut Settings<'_>) -> Self {
        Self {
            times: Dial::new(
                settings,
                "width",
                "How wide the sound is. 0 puts everything in the middle, 1 leaves it as it is, \
                 and more makes it wider. A sound that is the same in both speakers stays so.",
                1.5,
                0.0..=2.0,
            ),
            bass: Dial::ratio(
                settings,
                "bassMonoHz",
                "Moves what is below this into the middle, where bass sounds firm on any \
                 speaker. At 20 nothing is moved that anybody hears.",
                120.0,
                20.0..=500.0,
            ),
            below: OnePole::new(),
        }
    }
}

impl Effect for Width {
    fn process(&mut self, start: Time, audio: &mut Block, _: Option<&Block>) {
        let (times, basses) = (self.times.values(start), self.bass.values(start));
        for (i, frame) in audio.iter_mut().enumerate() {
            let [left, right] = *frame;
            let side = f64::midpoint(left, -right);
            let [bass] = self.below.below([side], basses[i]);
            *frame = widen([left - bass, right + bass], times[i]);
        }
    }

    fn tail(&self) -> Time {
        samples(OnePole::<1>::tail_seconds(&self.bass.range()))
    }
}
