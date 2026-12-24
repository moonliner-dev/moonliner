//! Turning ticks into seconds and into bars.

use crate::{
    TICKS_PER_QUARTER, ValidScore,
    model::{Meter, Tempo, Tick},
};

/// Finds where any tick of a score falls, in seconds and in bars.
///
/// Every answer is worked out from the start of the tempo or time signature that the
/// tick falls in. Rounding errors therefore don't build up from note to note.
///
/// ```
/// # let score = moonliner_score::ValidScore::from_json(
/// #     include_str!("../tests/fixtures/changes.json"),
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

#[derive(Clone, Debug)]
struct TempoSpan {
    at: Tick,
    seconds: f64,
    seconds_per_tick: f64,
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

    /// The time of a tick, in seconds from the start of the song.
    #[must_use]
    pub fn seconds(&self, tick: Tick) -> f64 {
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

/// How long a song of this length lasts, in seconds. The tempo changes must be valid.
pub(crate) fn duration(tempo: &[Tempo], length: Tick) -> f64 {
    tempo_spans(tempo)
        .last()
        .map_or(0.0, |span| span.seconds_at(length))
}

fn tempo_spans(tempo: &[Tempo]) -> Vec<TempoSpan> {
    let mut spans: Vec<TempoSpan> = Vec::with_capacity(tempo.len());
    for change in tempo {
        let seconds = spans.last().map_or(0.0, |span| span.seconds_at(change.at));
        spans.push(TempoSpan {
            at: change.at,
            seconds,
            seconds_per_tick: 60.0 / (change.bpm * f64::from(TICKS_PER_QUARTER)),
        });
    }
    spans
}

impl TempoSpan {
    fn seconds_at(&self, tick: Tick) -> f64 {
        self.seconds + f64::from(tick - self.at) * self.seconds_per_tick
    }
}

impl MeterSpan {
    /// Whole bars from the start of the song to a tick in this span.
    fn bars_until(&self, tick: Tick) -> u32 {
        self.bars_before + (tick - self.meter.at) / self.meter.ticks_per_bar()
    }
}
