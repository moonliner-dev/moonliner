//! How fast something goes up and down.

use moonliner_engine::{BLOCK, Control, SAMPLE_RATE, Settings, Time};

/// The speed of a slow movement, by the clock or by the tempo.
pub(crate) enum Pace {
    /// Turns in a second.
    Rate(Control),
    /// Seconds in a turn, which follow the tempo.
    Cycle(Control),
}

impl Pace {
    /// `rate` is how many turns there usually are in a second, and `cycle` is how many ticks a
    /// turn usually takes.
    pub(crate) fn new(settings: &mut Settings<'_>, rate: f64, cycle: f64) -> Self {
        let has_tempo = settings.choice(
            "timing",
            "What sets the speed of the movement: `rateHz`, or `cycleTicks`, which follows the \
             tempo.",
            &[("hertz", false), ("tempo", true)],
        );
        let rate = settings.ratio(
            "rateHz",
            "How often it moves up and down in a second. Below 1 it drifts, and from about 4 up \
             it wobbles. It only counts if `timing` is \"hertz\".",
            rate,
            // Anything faster would be a tone of its own.
            0.01..=10.0,
        );
        let cycle = settings.ticks(
            "cycleTicks",
            "How long it takes to move up and down once, where 960 is a quarter note. It only \
             counts if `timing` is \"tempo\".",
            cycle,
            240.0..=61_440.0,
        );
        if has_tempo {
            Self::Cycle(cycle)
        } else {
            Self::Rate(rate)
        }
    }

    /// How much of a turn goes by in each sample of a block.
    pub(crate) fn steps(&self, start: Time) -> [f64; BLOCK] {
        let samples = f64::from(SAMPLE_RATE);
        match self {
            Self::Rate(rate) => rate.values(start).map(|rate| rate / samples),
            Self::Cycle(cycle) => cycle.values(start).map(|seconds| 1.0 / (seconds * samples)),
        }
    }
}
