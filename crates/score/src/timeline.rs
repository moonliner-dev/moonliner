//! Turning ticks into seconds and into bars.

use std::iter;

use crate::{
    TICKS_PER_QUARTER, ValidScore,
    knob::Knob,
    model::{Meter, Tick},
};

/// How much the tempo changes from one piece of a line to the next, as a natural logarithm. It
/// is about 2%.
const TEMPO_STEP: f64 = 0.02;

/// Finds where any tick of a score falls, in seconds and in bars.
///
/// Every answer is worked out from the last tempo key or time signature before the tick, so
/// rounding errors don't build up from note to note.
///
/// ```
/// # let score = moonliner_score::ValidScore::from_json(
/// #     include_str!("../tests/fixtures/song.json"),
/// # )?;
/// use moonliner_score::{Position, Timeline};
///
/// let timeline = Timeline::new(&score);
///
/// // Two quarter notes in, at 120 beats per minute in 4/4.
/// assert_eq!(timeline.seconds(1920), 1.0);
/// assert_eq!(timeline.position(1920), Position { bar: 1, beat: 3, tick: 0 });
/// # Ok::<(), moonliner_score::ScoreError>(())
/// ```
#[derive(Clone, Debug)]
pub struct Timeline {
    tempo: Vec<TempoSpan>,
    meter: Vec<MeterSpan>,
}

/// A place in a song, counted from 1 the way musicians do.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Position {
    /// The bar. The first is 1.
    pub bar: u32,
    /// The beat in the bar. The first is 1.
    pub beat: u32,
    /// Ticks since the beat. The first is 0.
    pub tick: Tick,
}

/// A stretch in which the tempo stays the same or changes evenly.
#[derive(Clone, Debug)]
struct TempoSpan {
    at: f64,
    seconds: f64,
    bpm: f64,
    bpm_per_tick: f64,
}

#[derive(Clone, Debug)]
struct MeterSpan {
    bars_before: u32,
    meter: Meter,
}

/// The timeline of a song that stays at 120 beats per minute in 4/4.
impl Default for Timeline {
    fn default() -> Self {
        Self {
            tempo: tempo_spans(&120.0.into()),
            meter: vec![MeterSpan {
                bars_before: 0,
                meter: Meter {
                    at: 0,
                    beats: 4,
                    unit: 4,
                },
            }],
        }
    }
}

impl Timeline {
    /// Prepares the timeline of a score.
    #[must_use]
    pub fn new(score: &ValidScore) -> Self {
        let mut meter: Vec<MeterSpan> = Vec::with_capacity(score.meter.len());
        for change in &score.meter {
            let bars_before = meter.last().map_or(0, |span| span.bars_until(change.at));
            meter.push(MeterSpan {
                bars_before,
                meter: change.clone(),
            });
        }

        Self {
            tempo: tempo_spans(&score.tempo),
            meter,
        }
    }

    /// The time of a tick, in seconds from the start of the song. It can be between two
    /// whole ticks. Before the song, time passes as at its start.
    #[must_use]
    pub fn seconds(&self, tick: impl Into<f64>) -> f64 {
        let tick = tick.into();
        let next = self.tempo.partition_point(|span| span.at <= tick);
        self.tempo[next.max(1) - 1].seconds_at(tick)
    }

    /// Ticks between these two at which time starts to pass faster or slower. A line that is
    /// straight in ticks has to have a corner at each of them to be straight in seconds.
    ///
    /// While the tempo changes smoothly, there is one whenever it has changed by 2%, which is
    /// more than enough for the ear.
    pub fn tempo_changes(&self, from: f64, to: f64) -> impl Iterator<Item = f64> {
        let first = self.tempo.partition_point(|span| span.at <= from).max(1) - 1;
        let spans = self.tempo[first..].iter().enumerate();
        spans
            .take_while(move |(_, span)| span.at < to)
            .flat_map(move |(i, span)| {
                let next = self.tempo.get(first + i + 1).map_or(to, |next| next.at);
                span.changes(from)
                    .take_while(move |&tick| tick < next.min(to))
                    .filter(move |&tick| tick > from)
            })
    }

    /// How long a tick lasts just before this one and just after it, in seconds. The two are
    /// the same unless the tempo jumps here.
    #[must_use]
    pub fn seconds_per_tick(&self, tick: f64) -> [f64; 2] {
        let before = self.tempo.partition_point(|span| span.at < tick);
        let after = self.tempo.partition_point(|span| span.at <= tick);
        [before, after].map(|next| self.tempo[next.max(1) - 1].seconds_per_tick(tick))
    }

    /// The bar and beat of a tick.
    #[must_use]
    pub fn position(&self, tick: Tick) -> Position {
        let next = self.meter.partition_point(|span| span.meter.at <= tick);
        let span = &self.meter[next - 1];
        let in_bar = (tick - span.meter.at) % span.meter.ticks_per_bar();
        Position {
            bar: span.bars_until(tick) + 1,
            beat: in_bar / span.meter.ticks_per_beat() + 1,
            tick: in_bar % span.meter.ticks_per_beat(),
        }
    }
}

/// How long a song of this length lasts, in seconds. The tempo must be valid.
pub(crate) fn duration(tempo: &Knob, length: Tick) -> f64 {
    tempo_spans(tempo)
        .iter()
        .rfind(|span| span.at <= f64::from(length))
        .map_or(0.0, |span| span.seconds_at(length.into()))
}

fn tempo_spans(tempo: &Knob) -> Vec<TempoSpan> {
    let corners = tempo.corners(|bpm| bpm);
    // The tempo is level before the first corner.
    let start = (0.0, corners[0].1);
    let mut spans: Vec<TempoSpan> = Vec::with_capacity(corners.len() + 1);
    let all = || iter::once(start).chain(corners.iter().copied());
    for ((at, bpm), next) in all().zip(all().skip(1).map(Some).chain([None])) {
        let bpm_per_tick = next
            .filter(|&(end, _)| end > at)
            .map_or(0.0, |(end, target)| (target - bpm) / (end - at));
        spans.push(TempoSpan {
            at,
            seconds: spans.last().map_or(0.0, |span| span.seconds_at(at)),
            bpm,
            bpm_per_tick,
        });
    }
    spans
}

impl TempoSpan {
    /// The start of this stretch, and each tick at which the tempo is a step further. It may
    /// leave out those before `from`.
    fn changes(&self, from: f64) -> impl Iterator<Item = f64> {
        let step = TEMPO_STEP.copysign(self.bpm_per_tick);
        let is_steady = self.bpm_per_tick == 0.0;
        let steps_before = if is_steady || from <= self.at {
            0.0
        } else {
            libm::floor(libm::log(self.bpm_at(from) / self.bpm) / step)
        };
        let steps = iter::successors(Some(steps_before), |steps| Some(steps + 1.0));
        steps
            .take_while(move |&steps| steps == 0.0 || !is_steady)
            .map(move |steps| {
                let ticks = if steps == 0.0 {
                    0.0
                } else {
                    self.bpm * libm::expm1(steps * step) / self.bpm_per_tick
                };
                self.at + ticks
            })
    }

    fn bpm_at(&self, tick: f64) -> f64 {
        self.bpm + (tick - self.at) * self.bpm_per_tick
    }

    fn seconds_per_tick(&self, tick: f64) -> f64 {
        60.0 / (self.bpm_at(tick) * f64::from(TICKS_PER_QUARTER))
    }

    fn seconds_at(&self, tick: f64) -> f64 {
        let ticks = tick - self.at;
        let seconds_at_first_tempo = ticks * self.seconds_per_tick(self.at);
        // The time is the integral of one over the tempo, which is a logarithm.
        let change = ticks * self.bpm_per_tick / self.bpm;
        let stretch = if change == 0.0 {
            1.0
        } else {
            libm::log1p(change) / change
        };
        self.seconds + seconds_at_first_tempo * stretch
    }
}

impl MeterSpan {
    /// Whole bars from the start of the song to a tick in this span.
    fn bars_until(&self, tick: Tick) -> u32 {
        self.bars_before + (tick - self.meter.at) / self.meter.ticks_per_bar()
    }
}
