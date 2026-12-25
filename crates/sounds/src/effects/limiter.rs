//! A limiter.
//!
//! The way in which it looks ahead is described by Geraint Luff in [*Designing a
//! straightforward limiter*](https://signalsmith-audio.co.uk/writing/2022/limiter/).

mod interpolator;

use std::collections::VecDeque;

use moonliner_engine::{Block, Control, Effect, Frame, Settings, Time};

use crate::{
    controls::Dial,
    dsp::{FixedDelay, Lag, gain, level},
};
use interpolator::Interpolator;

/// How many samples the limiter looks ahead, which is 5 milliseconds.
const LATENCY: u16 = 240;

/// How many samples there are to turn the sound down, once a peak is found.
const FADE: u16 = LATENCY - Interpolator::LATENCY as u16;

/// The samples in each of two averages. The oldest that the second one still depends on went
/// into the first one `FADE` samples ago.
const AVERAGED: u16 = FADE / 2 + 1;

/// Turns the sound down in time before every peak, so that there is nothing to cut off.
///
/// No sample ever goes over the ceiling. The curve that a speaker makes of the samples, whose
/// highest point is known as the true peak, is only measured at four points for each of them.
/// It can go up to 0.2 dB over the ceiling in music, and 0.7 dB in noise at full level.
pub(crate) struct Limiter {
    gain: Dial,
    ceiling_db: Control,
    release: Control,
    interpolator: Interpolator,
    /// The sound of the time that the limiter looks ahead.
    waiting: FixedDelay<Frame>,
    highest: Highest,
    /// The part of the sound to take away, before it is smoothed.
    excess: Lag,
    averages: [Average; 2],
}

impl Limiter {
    pub(crate) fn new(settings: &mut Settings<'_>) -> Self {
        Self {
            gain: Dial::gain(
                settings,
                "gainDb",
                "Turns the sound up before it is limited. A few dB make a mix louder and denser, \
                 and more than about 6 dB flatten its drums.",
                0.0,
                0.0..=24.0,
            ),
            ceiling_db: settings.number(
                "ceilingDb",
                "The highest level that comes out, where 0 is full level. True peaks can go 0.2 dB \
                 over it. -1 leaves the room that an MP3 needs.",
                -1.0,
                -24.0..=0.0,
            ),
            release: settings.number(
                "releaseSeconds",
                "How long it takes to turn the sound up again after a peak. A short release is \
                 louder but can make the bass rough, and a long one is clean but can pump.",
                0.1,
                0.001..=5.0,
            ),
            interpolator: Interpolator::new(),
            waiting: FixedDelay::new(LATENCY.into()),
            highest: Highest(VecDeque::new()),
            excess: Lag::at(0.0),
            averages: [Average::new(), Average::new()],
        }
    }
}

impl Effect for Limiter {
    fn process(&mut self, start: Time, audio: &mut Block, _: Option<&Block>) {
        let gain_in = self.gain.values(start);
        let release = self.release.values(start);
        // The ceiling can move, so each part has to be read for the sound that it is about.
        let measured = start - Time::from(Interpolator::LATENCY);
        let ceiling_measured = self.ceiling_db.values(measured).map(gain);
        let ceiling_out = self.ceiling_db.values(start - self.latency()).map(gain);
        for ((i, frame), now) in audio.iter_mut().enumerate().zip(start..) {
            let loud = frame.map(|sample| sample * gain_in[i]);
            let points = self.interpolator.process(loud).map(level);
            let true_peak = points.into_iter().fold(0.0, f64::max);
            let excess = (1.0 - ceiling_measured[i] / true_peak).max(0.0);
            // This stays up from a peak until it is out, and all that is averaged by then is
            // at least as high. The average is therefore high enough as well.
            let highest = self.highest.next(now, excess);
            let mut excess = self.excess.down_towards(highest, release[i]);
            for average in &mut self.averages {
                excess = average.next(excess);
            }
            let limited = self
                .waiting
                .process(loud)
                .map(|sample| sample * (1.0 - excess));
            let ceiling = ceiling_out[i];
            debug_assert!(
                level(limited) <= ceiling * (1.0 + 1e-9),
                "the limiter wasn't down in time"
            );
            // Rounding can still leave a sample a hair above it.
            *frame = limited.map(|sample| sample.clamp(-ceiling, ceiling));
        }
    }

    fn latency(&self) -> Time {
        LATENCY.into()
    }
}

/// Finds the highest value of a time that is one sample longer than the fade, because a peak
/// can be between two samples and both have to be down.
///
/// It only keeps values that can still become the highest, which are those that no later one
/// has reached. They are therefore in order, with the highest first.
struct Highest(VecDeque<(Time, f64)>);

impl Highest {
    fn next(&mut self, now: Time, value: f64) -> f64 {
        while self.0.back().is_some_and(|&(_, last)| last <= value) {
            self.0.pop_back();
        }
        self.0.push_back((now, value));
        let oldest = now - Time::from(FADE) - 1;
        while self.0.front().is_some_and(|&(time, _)| time < oldest) {
            self.0.pop_front();
        }
        self.0.front().map_or(value, |&(_, highest)| highest)
    }
}

/// The average of the last `AVERAGED` values.
struct Average {
    values: FixedDelay<f64>,
    sum: f64,
}

impl Average {
    fn new() -> Self {
        Self {
            values: FixedDelay::new(AVERAGED.into()),
            sum: 0.0,
        }
    }

    fn next(&mut self, value: f64) -> f64 {
        self.sum += value - self.values.process(value);
        self.sum / f64::from(AVERAGED)
    }
}
