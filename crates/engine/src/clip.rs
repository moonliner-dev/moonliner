//! Playing a piece of a recording.

use moonliner_score as score;

use crate::{
    audio::{Frame, Time, samples},
    library::Recording,
    sound::Voice,
};

/// Seconds that a clip takes to fade in or out where it cuts into the recording, so that it
/// doesn't click.
const FADE: f64 = 0.002;

pub(crate) struct Clip {
    recording: Recording,
    /// Where the recording would start if nothing was left out.
    origin: Time,
    /// When each fade is over. Without a cut there is none.
    fade_in: Option<Time>,
    fade_out: Option<Time>,
    /// When there is something to hear.
    pub(crate) start: Time,
    pub(crate) end: Time,
}

impl Clip {
    /// Both fades come just before the cut. A clip that is cut in two then sounds as if it
    /// was still whole, and the first sound after a cut is at its full level.
    pub(crate) fn new(clip: &score::Clip, recording: Recording, start: Time, end: Time) -> Self {
        let skip = samples(clip.skip_seconds);
        let origin = start - skip;
        let length = Time::try_from(recording.len()).unwrap_or(Time::MAX);
        let over = origin.saturating_add(length);
        Self {
            recording,
            origin,
            fade_in: (skip > 0).then_some(start),
            fade_out: (end < over).then_some(end),
            // What comes before the song is never heard, so it mustn't reach an echo either.
            start: (start - samples(FADE)).max(origin).max(0),
            end: end.min(over),
        }
    }
}

impl Voice for Clip {
    fn process(&mut self, start: Time, out: &mut [Frame]) {
        let fade = f64::from(samples(FADE));
        let from = usize::try_from(start - self.origin).unwrap_or(0);
        let left = |end: Time, now: Time| (f64::from(end - now) / fade).clamp(0.0, 1.0);
        for ((frame, recorded), now) in out.iter_mut().zip(&self.recording[from..]).zip(start..) {
            let rise = self.fade_in.map_or(1.0, |end| 1.0 - left(end, now));
            let fall = self.fade_out.map_or(1.0, |end| left(end, now));
            *frame = recorded.map(|sample| f64::from(sample) * rise * fall);
        }
    }
}
