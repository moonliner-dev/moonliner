//! Moving through a recording.

use moonliner_engine::{Frame, Recording};

use super::{repeat::Repeat, resampler::Resampler};
use crate::dsp::whole;

/// Reads a recording from some place onwards.
pub(super) struct Player {
    recording: Recording,
    repeat: Option<Repeat>,
    resampler: &'static Resampler,
    /// How many samples of the recording come before the place that is played next.
    place: f64,
}

impl Player {
    pub(super) fn new(recording: Recording, repeat: Option<Repeat>, place: usize) -> Self {
        #[expect(clippy::cast_precision_loss, reason = "it is far below 2^52")]
        let place = place as f64;
        Self {
            recording,
            repeat,
            resampler: Resampler::shared(),
            place,
        }
    }

    /// The next frame. The one after it is `speed` samples further in the recording.
    pub(super) fn next(&mut self, speed: f64) -> Frame {
        let (place, at) = (self.place, whole(self.place));
        self.place += speed;
        if speed <= 1.0 && place.fract() == 0.0 {
            return self.frame(at);
        }
        let reach = Resampler::reach(speed);
        let (first, last) = ((at + 1).saturating_sub(reach), at + 1 + reach);
        #[expect(clippy::cast_precision_loss, reason = "it is far below 2^52")]
        let place = place - first as f64;
        let plain_until = self
            .repeat
            .as_ref()
            .map_or(self.recording.len(), Repeat::first_change);
        if last <= plain_until {
            let frames = self.recording[first..last].iter();
            let frames = frames.map(|frame| frame.map(f64::from));
            return self.resampler.read(frames, place, speed);
        }
        let frames = (first..last).map(|at| self.frame(at));
        self.resampler.read(frames, place, speed)
    }

    /// Leaves out a frame that nobody hears.
    pub(super) fn skip(&mut self, speed: f64) {
        self.place += speed;
    }

    fn frame(&self, at: usize) -> Frame {
        match &self.repeat {
            Some(repeat) => repeat.frame(&self.recording, at),
            None => self
                .recording
                .get(at)
                .map_or([0.0; 2], |frame| frame.map(f64::from)),
        }
    }
}
