//! Playing a piece of a recording.

use crate::{
    audio::{Frame, Sample, samples},
    library::Recording,
    sound::Voice,
};

/// Seconds that a clip takes to fade in or out where it cuts into the recording, so that it
/// doesn't click.
const FADE: f64 = 0.002;

pub(crate) struct Clip {
    recording: Recording,
    start: Sample,
    end: Sample,
    /// Frames to leave out at the start of the recording.
    skip: usize,
    fades_in: bool,
    fades_out: bool,
}

impl Clip {
    pub(crate) fn new(recording: Recording, start: Sample, end: Sample, skip: Sample) -> Self {
        let skip = usize::try_from(skip).unwrap_or(0).min(recording.len());
        let left = Sample::try_from(recording.len() - skip).unwrap_or(Sample::MAX);
        Self {
            end: end.min(start.saturating_add(left)),
            fades_out: end - start < left,
            fades_in: skip > 0,
            recording,
            start,
            skip,
        }
    }
}

impl Voice for Clip {
    fn end(&self) -> Sample {
        self.end
    }

    fn process(&mut self, start: Sample, out: &mut [Frame]) {
        let fade = f64::from(samples(FADE));
        let frames = &self.recording[self.skip..];
        self.skip += out.len();
        for ((frame, recorded), now) in out.iter_mut().zip(frames).zip(start..) {
            let mut gain = 1.0_f64;
            if self.fades_in {
                gain = gain.min(f64::from(now - self.start) / fade);
            }
            if self.fades_out {
                gain = gain.min(f64::from(self.end - now) / fade);
            }
            *frame = recorded.map(|sample| f64::from(sample) * gain);
        }
    }
}
