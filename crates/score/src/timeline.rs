//! Turning ticks into seconds and into bars.

use std::iter;

use crate::{
    TICKS_PER_QUARTER, ValidScore,
    knob::Knob,
    model::{Meter, Tick},
};

/// Finds where any tick of a score falls, in seconds and in bars.
///
/// Every answer is worked out from the last tempo key or time signature before the tick. Rounding errors therefore don't build up from note to note.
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
    /// whole ticks.
    #[must_use]
    pub fn seconds(&self, tick: impl Into<f64>) -> f64 {
        let tick = tick.into();
        let next = self.tempo.partition_point(|span| span.at <= tick);
        self.tempo[next - 1].seconds_at(tick)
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
    let corners = tempo.corners();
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
    fn seconds_at(&self, tick: f64) -> f64 {
        let ticks = tick - self.at;
        let seconds_at_first_tempo = ticks * 60.0 / (self.bpm * f64::from(TICKS_PER_QUARTER));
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
