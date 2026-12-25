//! A ducker.
//!
//! It looks for the start of each hit in the way that J. P. Bello and others describe in [*A
//! Tutorial on Onset Detection in Music Signals*](https://doi.org/10.1109/TSA.2005.851998): in a
//! part of the spectrum where hits stand out, it follows how loud the sound is, and compares that
//! with what it just was. Only the ratio counts, so a quiet hit is found as well as a loud one.

use moonliner_engine::{Block, Control, Effect, Frame, SAMPLE_RATE, SILENCE, Settings, Time};

use crate::{
    controls::{Dial, GLIDE},
    dsp::{EnvelopeCurve, FLAT_Q, FilterShape, FixedDelay, Lag, Memo, StateVariable, gain, level},
};

/// How many samples the ducker looks ahead, which is 5 milliseconds. The sound takes this long to
/// go down, so it is out of the way when the hit starts. Any faster, and a bass would click.
const LATENCY: u16 = 240;

/// Turns the sound down by the same amount whenever something else hits.
pub(crate) struct Duck {
    depth_db: Control,
    /// Seconds from a hit until the sound is all the way back.
    release: Control,
    curve: Dial,
    shape: Memo<f64, EnvelopeCurve>,
    hits: Hits,
    /// The sound of the time that the ducker looks ahead.
    waiting: FixedDelay<Frame>,
    /// The part of the sound that is taken away at the depth.
    depth: Lag,
    taken: Memo<f64, f64>,
    /// How far the sound is down, from 0 to 1 at the depth.
    down: f64,
    /// Where it was at the last hit.
    down_before: f64,
    /// How many samples it has been going down since then.
    falling: u16,
    /// How far it has come back since then, from 0 to 1.
    back: f64,
}

impl Duck {
    pub(crate) fn new(settings: &mut Settings<'_>) -> Self {
        settings.needs_sidechain();
        let depth_db = settings.number(
            "depthDb",
            "How far the sound goes down at each hit, however loud the hit is. 2 is felt more \
             than heard, 6 makes room for a kick, and from about 12 up the sound pumps.",
            6.0,
            0.0..=60.0,
        );
        Self {
            depth: Lag::at(taken(depth_db.at(0))),
            depth_db,
            release: release(settings),
            curve: Dial::new(
                settings,
                "curve",
                "How the sound comes back: in a straight line at 0, fast at first above 0, and \
                 fast at the end below 0, which leaves more room for a long kick.",
                0.0,
                -1.0..=1.0,
            ),
            shape: Memo::new(),
            hits: Hits::new(),
            waiting: FixedDelay::new(LATENCY.into()),
            taken: Memo::new(),
            down: 0.0,
            down_before: 0.0,
            falling: LATENCY,
            back: 1.0,
        }
    }
}

impl Effect for Duck {
    fn process(&mut self, start: Time, audio: &mut Block, sidechain: Option<&Block>) {
        let heard = sidechain.unwrap_or(&SILENCE);
        // The knobs are read for the sound that comes out.
        let start = start - self.latency();
        let depth_db = self.depth_db.values(start);
        let (releases, curves) = (self.release.values(start), self.curve.values(start));
        for (i, frame) in audio.iter_mut().enumerate() {
            if self.hits.next(heard[i]) {
                self.down_before = self.down;
                self.falling = 0;
                self.back = 0.0;
            }
            self.down = if self.falling < LATENCY {
                self.falling += 1;
                let way = f64::from(self.falling) / f64::from(LATENCY);
                // This has no corners at its ends.
                self.down_before + (1.0 - self.down_before) * way * way * (3.0 - 2.0 * way)
            } else {
                let shape = self.shape.get(curves[i], EnvelopeCurve::new);
                let down = 1.0 - shape.at(self.back);
                let step = 1.0 / (releases[i] * f64::from(SAMPLE_RATE));
                self.back = (self.back + step).min(1.0);
                down
            };
            let depth = self
                .depth
                .towards(self.taken.get(depth_db[i], taken), GLIDE);
            let gain = 1.0 - depth * self.down;
            *frame = self.waiting.process(*frame).map(|sample| sample * gain);
        }
    }

    fn latency(&self) -> Time {
        LATENCY.into()
    }
}

/// The seconds that the sound takes to come back, by the clock or by the tempo.
fn release(settings: &mut Settings<'_>) -> Control {
    let has_tempo = settings.choice(
        "timing",
        "What sets how long the sound takes to come back: `releaseSeconds`, or \
         `releaseTicks`, which follows the tempo.",
        &[("seconds", false), ("tempo", true)],
    );
    let seconds = settings.number(
        "releaseSeconds",
        "How long after the start of a hit the sound is all the way back. If the next hit \
         comes first, it goes down again from where it is. It only counts if `timing` is \
         \"seconds\".",
        0.2,
        0.02..=5.0,
    );
    let ticks = settings.ticks(
        "releaseTicks",
        "The same in ticks, where 960 is a quarter note. With a kick on every beat, 480 is \
         back halfway to the next, and 960 never rests. It only counts if `timing` is \
         \"tempo\".",
        480.0,
        60.0..=7680.0,
    );
    if has_tempo { ticks } else { seconds }
}

/// The part of a sound that is gone when it is this many decibels down.
fn taken(db: f64) -> f64 {
    1.0 - gain(-db)
}

/// Finds the start of each hit.
///
/// It listens between the bass and the highs. The long tail of a kick is lower than that and a hat
/// is higher, but a kick, a snare or a clap starts right there. The numbers were found by trying
/// many on the drums of this crate, for the most hits that are found and the fewest that aren't
/// there.
struct Hits {
    low_cut: StateVariable,
    high_cut: StateVariable,
    /// How loud the sound is there, and as a whole.
    middle: Lag,
    whole: Lag,
    /// How loud it was there a moment ago.
    before: Lag,
    /// How many samples ago the last hit was.
    since: Time,
}

impl Hits {
    /// Where it listens, in hertz.
    const LOWEST: f64 = 300.0;
    const HIGHEST: f64 = 800.0;

    /// Seconds in which the level falls. This is longer than a wave of the lowest bass, so that the
    /// waves themselves don't look like hits.
    const FALL: f64 = 0.03;
    /// Seconds that a moment lasts.
    const MOMENT: f64 = 0.003;

    /// How many times louder than a moment ago a hit is, which is a bit more than 4 dB.
    const JUMP: f64 = 1.65;
    /// The part of the whole level that a hit has there, which is -20 dB. Hats have less, and so
    /// does a bass that stops.
    const PART: f64 = 0.1;
    /// The level below which there is only noise, which is -60 dB.
    const NOISE: f64 = 0.001;

    /// The least samples between two hits, which is 40 milliseconds. What is closer sounds like one,
    /// such as the hands of a clap.
    const APART: Time = 1920;

    fn new() -> Self {
        Self {
            low_cut: StateVariable::new(),
            high_cut: StateVariable::new(),
            middle: Lag::at(0.0),
            whole: Lag::at(0.0),
            before: Lag::at(0.0),
            since: Self::APART,
        }
    }

    /// Whether a hit starts at the next frame.
    fn next(&mut self, frame: Frame) -> bool {
        let above = self
            .low_cut
            .process(frame, FilterShape::HighPass, Self::LOWEST, FLAT_Q);
        let between = self
            .high_cut
            .process(above, FilterShape::LowPass, Self::HIGHEST, FLAT_Q);
        let middle = self.middle.down_towards(level(between), Self::FALL);
        let whole = self.whole.down_towards(level(frame), Self::FALL);
        let before = self.before.towards(middle, Self::MOMENT);
        let least = (Self::JUMP * before)
            .max(Self::PART * whole)
            .max(Self::NOISE);
        let is_hit = middle > least && self.since >= Self::APART;
        self.since = if is_hit {
            0
        } else {
            self.since.saturating_add(1)
        };
        is_hit
    }
}
