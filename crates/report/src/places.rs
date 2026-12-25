//! Where the bars and sections of a song are.

use std::ops::Range;

use moonliner_engine::samples;
use moonliner_score::{Knob, TICKS_PER_QUARTER, Tick, Timeline, ValidScore};

use crate::{report::Place, summary::tenth};

/// A note plays in a stretch if this much of it is there, in ticks, or half of a shorter note.
/// Without this, one that comes a hair too early would count for the bar before.
const ENOUGH: Tick = TICKS_PER_QUARTER / 2;

/// How much too early a note can come and still count for the bar after it, in ticks.
const EARLY: Tick = TICKS_PER_QUARTER / 8;

/// A stretch of a song.
#[derive(Clone, Debug)]
pub(crate) struct Stretch {
    pub(crate) name: String,
    pub(crate) place: Place,
    ticks: Range<Tick>,
    samples: Range<usize>,
}

impl Stretch {
    fn new(name: &str, ticks: Range<Tick>, timeline: &Timeline) -> Self {
        let seconds = [ticks.start, ticks.end].map(|tick| timeline.seconds(tick));
        let [start, end] = seconds.map(|seconds| usize::try_from(samples(seconds)).unwrap_or(0));
        Self {
            name: name.to_owned(),
            place: Place {
                bars: [ticks.start, ticks.end - 1].map(|tick| timeline.position(tick).bar),
                seconds: seconds.map(tenth),
            },
            ticks,
            samples: start..end,
        }
    }

    /// Every bar of a song.
    pub(crate) fn bars(score: &ValidScore, timeline: &Timeline) -> Vec<Self> {
        let mut bars = Vec::new();
        let mut at = 0;
        while at < score.length {
            let next = score.meter.partition_point(|meter| meter.at <= at);
            let meter = &score.meter[next - 1];
            let end = at + meter.beats * TICKS_PER_QUARTER * 4 / meter.unit;
            bars.push(Self::new("", at..end.min(score.length), timeline));
            at = end;
        }
        bars
    }

    /// The sections of a song. What comes before the first one is a section as well.
    pub(crate) fn sections(score: &ValidScore, timeline: &Timeline) -> Vec<Self> {
        let named = score.sections.iter();
        let mut starts: Vec<_> = named.map(|section| (section.at, &*section.name)).collect();
        if starts.first().is_none_or(|&(at, _)| at > 0) {
            starts.insert(0, (0, "start"));
        }
        let ends = starts[1..].iter().map(|&(at, _)| at).chain([score.length]);
        let sections = starts.iter().zip(ends);
        sections
            .map(|(&(at, name), end)| Self::new(name, at..end, timeline))
            .collect()
    }

    /// Whether a note or a clip plays here, and not just the edge of one.
    pub(crate) fn has(&self, at: Tick, length: Tick) -> bool {
        let inside = (at + length).min(self.ticks.end);
        let inside = inside.saturating_sub(at.max(self.ticks.start));
        inside > 0 && inside >= ENOUGH.min(length / 2)
    }

    pub(crate) fn starts(&self, at: Tick) -> bool {
        self.ticks.contains(&at)
    }

    /// Whether a note or a clip is played here, and doesn't just go on from before.
    pub(crate) fn has_start(&self, at: Tick, length: Tick) -> bool {
        self.has(at, length) && at + EARLY >= self.ticks.start
    }

    /// The part of some measurements that belongs here, if there is one every `step` samples.
    pub(crate) fn of<'a, T>(&self, measured: &'a [T], step: usize) -> &'a [T] {
        let place = |sample: usize| (sample / step).min(measured.len());
        &measured[place(self.samples.start)..place(self.samples.end)]
    }

    pub(crate) fn contains(&self, sample: usize) -> bool {
        self.samples.contains(&sample)
    }
}

/// The value of a knob at any time, close enough for measuring.
pub(crate) struct Line(Vec<(f64, f64)>);

impl Line {
    pub(crate) fn new(knob: &Knob, timeline: &Timeline) -> Self {
        let corners = knob.corners(|value| value).into_iter();
        Self(
            corners
                .map(|(tick, value)| (timeline.seconds(tick), value))
                .collect(),
        )
    }

    pub(crate) fn at(&self, seconds: f64) -> f64 {
        let next = self.0.partition_point(|&(at, _)| at <= seconds);
        match (&self.0[..next], &self.0[next..]) {
            (&[.., (start, from)], &[(end, to), ..]) => {
                from + (to - from) * (seconds - start) / (end - start)
            }
            (&[.., (_, level)], []) | ([], &[(_, level), ..]) => level,
            ([], []) => 0.0,
        }
    }
}
