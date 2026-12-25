//! Knobs as instruments and effects read them.

use std::{
    f64::consts::{LN_2, LN_10},
    ops::RangeInclusive,
    sync::Arc,
};

use moonliner_score::{Knob, Tick, Timeline};

use crate::audio::{BLOCK, BLOCK_TIME, FADE, SAMPLE_RATE, Time, samples};

/// A knob with a value for every sample. It is cheap to clone, so every voice can have its
/// own.
#[derive(Clone, Debug)]
pub struct Control(Movement);

#[derive(Clone, Debug)]
enum Movement {
    Still(f64),
    Moving {
        /// Corners of a line, as samples and heights. The line is level on both sides.
        corners: Arc<[(f64, f64)]>,
        scale: Scale,
    },
}

/// What the height of a line stands for.
#[derive(Clone, Copy, Debug)]
enum Scale {
    /// The value.
    Linear,
    /// The logarithm of the value. A straight line then changes the value by the same ratio
    /// in the same time, which is how the ear hears pitch and loudness.
    Logarithmic,
}

impl Control {
    /// The value of a knob. Its keys count from `origin`.
    pub(crate) fn number(knob: &Knob, origin: Tick, timeline: &Timeline) -> Self {
        Self::new(knob, origin, timeline, Scale::Linear, |value| value)
    }

    /// The same, but moving by the same ratio in the same time. The values must be above 0.
    pub(crate) fn ratio(knob: &Knob, origin: Tick, timeline: &Timeline) -> Self {
        Self::new(knob, origin, timeline, Scale::Logarithmic, libm::log)
    }

    /// The gain of a level in decibels. 0 dB is 1, and every 20 dB is a factor of 10.
    pub(crate) fn gain(knob: &Knob, origin: Tick, timeline: &Timeline) -> Self {
        Self::new(knob, origin, timeline, Scale::Logarithmic, |db| {
            db * LN_10 / 20.0
        })
    }

    /// The frequency in hertz of a pitch that is bent by some semitones. Pitch 69 is A at
    /// 440 Hz.
    pub(crate) fn frequency(pitch: f64, bend: &Knob, origin: Tick, timeline: &Timeline) -> Self {
        Self::new(bend, origin, timeline, Scale::Logarithmic, |bend| {
            libm::log(440.0) + (pitch + bend - 69.0) * LN_2 / 12.0
        })
    }

    fn new(
        knob: &Knob,
        origin: Tick,
        timeline: &Timeline,
        scale: Scale,
        height: impl Fn(f64) -> f64,
    ) -> Self {
        let corners = knob.corners(height);
        if let [(_, height)] = corners[..] {
            return Self(Movement::Still(scale.value(height)));
        }
        let line = with_tempo_changes(corners, origin, timeline);
        Self::along(line, timeline, scale)
    }

    /// How many seconds a number of ticks last at the tempo of each moment.
    pub(crate) fn ticks(knob: &Knob, timeline: &Timeline) -> Self {
        let line = with_tempo_changes(knob.corners(|ticks| ticks), 0, timeline);
        let (first, last) = (line[0], line[line.len() - 1]);
        // The tempo also changes while the knob stays where it is.
        let before = timeline.tempo_changes(0.0, first.0);
        let after = timeline.tempo_changes(last.0, f64::INFINITY);
        let before = before.map(|at| (at, first.1));
        let after = after.map(|at| (at, last.1));
        let corners = before.chain(line).chain(after).flat_map(|(at, ticks)| {
            timeline
                .seconds_per_tick(at)
                .map(|seconds| (at, ticks * seconds))
        });
        Self::along(corners.collect(), timeline, Scale::Linear)
    }

    /// Follows a line whose corners are given in ticks.
    fn along(mut line: Vec<(f64, f64)>, timeline: &Timeline, scale: Scale) -> Self {
        // Notes start on whole samples as well. A knob that jumps together with a note then
        // does so on the same sample.
        for (at, _) in &mut line {
            *at = f64::from(samples(timeline.seconds(*at)));
        }
        Self(Movement::Moving {
            corners: line.into(),
            scale,
        })
    }

    /// The lowest and the highest value that the knob can have. They are the same if it never
    /// moves. If it jumps more than once at the same moment, the range includes values that are
    /// never heard.
    ///
    /// An effect can use this to work out how long it can ring or how much memory it needs,
    /// and to leave out a part that is turned off for the whole song.
    #[must_use]
    pub fn range(&self) -> RangeInclusive<f64> {
        match &self.0 {
            Movement::Still(value) => *value..=*value,
            Movement::Moving { corners, scale } => {
                let heights = corners.iter().map(|&(_, height)| height);
                let lowest = heights.clone().fold(f64::INFINITY, f64::min);
                let highest = heights.fold(f64::NEG_INFINITY, f64::max);
                scale.value(lowest)..=scale.value(highest)
            }
        }
    }

    /// The value at one moment, such as the start of a note.
    #[must_use]
    pub fn at(&self, time: Time) -> f64 {
        self.values(time)[0]
    }

    /// The values from a time onwards, one for each frame of a block.
    #[must_use]
    pub fn values(&self, start: Time) -> [f64; BLOCK] {
        let (corners, scale) = match &self.0 {
            Movement::Still(value) => return [*value; BLOCK],
            Movement::Moving { corners, scale } => (corners, scale),
        };
        let mut values = [0.0; BLOCK];
        let mut next = corners.partition_point(|&(at, _)| at <= f64::from(start));
        for (value, now) in values.iter_mut().zip((start..).map(f64::from)) {
            while corners.get(next).is_some_and(|&(at, _)| at <= now) {
                next += 1;
            }
            *value = scale.value(match (&corners[..next], &corners[next..]) {
                (&[.., start], &[end, ..]) => between(start, end, now),
                (&[.., (_, level)], []) | ([], &[(_, level), ..]) => level,
                ([], []) => unreachable!("a knob has at least one key"),
            });
        }
        values
    }
}

/// A gain or a pan, which doesn't jump, because the sound would click. It fades just before the
/// moment of the jump, as a clip does before a cut. What starts at that moment is then heard as it
/// should be from its first sample onwards.
pub(crate) struct Faded {
    control: Control,
    jumps: Vec<Jump>,
}

struct Jump {
    /// When the fade starts, and when the jump is over.
    start: Time,
    end: Time,
    /// The value from then on.
    after: f64,
}

impl From<Control> for Faded {
    fn from(control: Control) -> Self {
        let mut jumps: Vec<Jump> = Vec::new();
        if let Movement::Moving { corners, scale } = &control.0 {
            // The corners are at whole samples.
            let time = |corner: &(f64, f64)| samples(corner.0 / f64::from(SAMPLE_RATE));
            for corners in corners.chunk_by(|corner, next| time(corner) == time(next)) {
                let last = corners[corners.len() - 1];
                if corners.len() > 1 {
                    let end = time(&last);
                    let before = jumps.last().map_or(Time::MIN, |jump| jump.end);
                    jumps.push(Jump {
                        start: (end - samples(FADE)).max(before),
                        end,
                        after: scale.value(last.1),
                    });
                }
            }
        }
        Self { control, jumps }
    }
}

impl Faded {
    pub(crate) fn values(&self, start: Time) -> [f64; BLOCK] {
        let mut values = self.control.values(start);
        let next = self.jumps.partition_point(|jump| jump.end <= start);
        for jump in &self.jumps[next..] {
            if jump.start >= start + BLOCK_TIME {
                break;
            }
            for (value, now) in values.iter_mut().zip(start..) {
                if (jump.start..jump.end).contains(&now) {
                    let way = f64::from(now - jump.start) / f64::from(jump.end - jump.start);
                    // This has no corners at its ends.
                    *value += (jump.after - *value) * way * way * (3.0 - 2.0 * way);
                }
            }
        }
        values
    }
}

impl Scale {
    fn value(self, height: f64) -> f64 {
        match self {
            Self::Linear => height,
            Self::Logarithmic => libm::exp(height),
        }
    }
}

/// Adds a corner wherever the tempo changes, because the line is straight in ticks. The keys
/// count from `origin`.
fn with_tempo_changes(
    corners: Vec<(f64, f64)>,
    origin: Tick,
    timeline: &Timeline,
) -> Vec<(f64, f64)> {
    let mut line: Vec<(f64, f64)> = Vec::with_capacity(corners.len());
    for (at, height) in corners {
        let end = (f64::from(origin) + at, height);
        if let Some(&start) = line.last() {
            let changes = timeline.tempo_changes(start.0, end.0);
            line.extend(changes.map(|tick| (tick, between(start, end, tick))));
        }
        line.push(end);
    }
    line
}

/// The height at a time on the straight line between two corners.
fn between((start, from): (f64, f64), (end, to): (f64, f64), time: f64) -> f64 {
    let height = from + (to - from) * (time - start) / (end - start);
    // Rounding could put it a hair past the end, and out of the range of the knob.
    height.clamp(from.min(to), from.max(to))
}
