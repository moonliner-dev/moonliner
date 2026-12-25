//! Repeats that fade away.

use std::{collections::VecDeque, iter};

use moonliner_engine::{Block, Control, Effect, SAMPLE_RATE, Settings, Time, samples};

use crate::{
    controls::Dial,
    dsp::{LONGEST_TAIL, Lag, Line, OnePole, blend, or_silence, until_quiet, warp},
};

/// Seconds that the motor takes to get most of the way to another speed.
const INERTIA: f64 = 0.02;

/// Repeats the sound again and again, like a tape machine that records its own output.
pub(crate) struct Delay {
    is_ping_pong: bool,
    /// Seconds from one repeat to the next.
    time: Control,
    feedback: Dial,
    low_cut: Dial,
    high_cut: Dial,
    mix: Dial,
    tape: Tape,
    line: Line<2>,
    below_low_cut: OnePole<2>,
    below_high_cut: OnePole<2>,
}

impl Delay {
    pub(crate) fn new(settings: &mut Settings<'_>) -> Self {
        let time = settings.ticks(
            "timeTicks",
            "The time from one repeat to the next, where 960 is a quarter note. 720 falls \
             between the beats, and 960 right on them. When it moves, the repeats slide in \
             pitch like on a tape machine.",
            720.0,
            30.0..=7680.0,
        );
        Self {
            is_ping_pong: settings.choice(
                "mode",
                "Whether the repeats stay where the sound is, or jump from the left to the right \
                 speaker and back.",
                &[("straight", false), ("pingPong", true)],
            ),
            feedback: Dial::new(
                settings,
                "feedback",
                "How loud each repeat is next to the one before. At 0 there is a single repeat, \
                 at 0.4 about four are heard, and near the top they go on and on.",
                0.4,
                0.0..=0.95,
            ),
            low_cut: Dial::ratio(
                settings,
                "lowCutHz",
                "Takes away what is below this, again with every repeat. Raise it if the repeats \
                 make the bass muddy.",
                150.0,
                20.0..=2000.0,
            ),
            high_cut: Dial::ratio(
                settings,
                "highCutHz",
                "Takes away what is above this, again with every repeat. The lower it is, the \
                 darker and further away the repeats get, like on old tape.",
                6000.0,
                200.0..=20_000.0,
            ),
            mix: Dial::new(
                settings,
                "mix",
                "How loud the repeats are. Up to 0.5 they are added to the sound that came in, \
                 which only then gets quieter. On a bus, set it to 1.",
                0.2,
                0.0..=1.0,
            ),
            tape: Tape::new(time.at(0)),
            line: Line::new(time.range().end() * f64::from(SAMPLE_RATE)),
            time,
            below_low_cut: OnePole::new(),
            below_high_cut: OnePole::new(),
        }
    }
}

impl Effect for Delay {
    fn process(&mut self, start: Time, audio: &mut Block, _: Option<&Block>) {
        let (times, feedbacks) = (self.time.values(start), self.feedback.values(start));
        let (low_cuts, high_cuts) = (self.low_cut.values(start), self.high_cut.values(start));
        let mixes = self.mix.values(start);
        for (i, frame) in audio.iter_mut().enumerate() {
            let recorded = self.line.read(self.tape.play(times[i]));
            let lows = self.below_high_cut.below(recorded, high_cuts[i]);
            let rumble = self.below_low_cut.below(lows, low_cuts[i]);
            let repeat = [0, 1].map(|side| lows[side] - rumble[side]);

            let [left, right] = *frame;
            let [again_left, again_right] = repeat.map(|sample| sample * feedbacks[i]);
            let recording = if self.is_ping_pong {
                [f64::midpoint(left, right) + again_right, again_left]
            } else {
                [left + again_left, right + again_right]
            };
            self.line.write(recording.map(or_silence));
            *frame = blend(*frame, repeat, mixes[i]);
        }
    }

    fn tail(&self) -> Time {
        let (low_cut, high_cut) = (self.low_cut.range(), self.high_cut.range());
        // What passes both filters best is halfway between their cutoffs, and still loses this
        // much each time.
        let (low, high) = (warp(*low_cut.start()), warp(*high_cut.end()));
        let passed = high / (low + high);
        let kept = passed * self.feedback.range().end();
        let repeats = until_quiet(*self.time.range().end(), passed, kept);
        samples((repeats + OnePole::<2>::tail_seconds(&self.low_cut.range())).min(LONGEST_TAIL))
    }
}

/// A tape that runs past a recording head and then a playing head.
///
/// The time from one to the other is changed by the speed of the motor. What is already on
/// the tape then sounds higher or lower until all of it has gone by. If the time is a number
/// of beats, the tape runs with the tempo, and even that sound is played on its beat.
///
/// This is also how V. Zavalishin and J. D. Parker describe it in [*Efficient emulation of
/// tape-like delay modulation
/// behavior*](https://dafx.de/paper-archive/details/HeLd0OAtZr6hPw_63LViZg).
struct Tape {
    /// How far the tape moves in one sample, where 1 is from one head to the other.
    speed: Lag,
    /// How far the tape had moved at each sample since the one that is at the playing head.
    moved: VecDeque<f64>,
}

impl Tape {
    /// The tape has been running at its first speed all along.
    fn new(seconds: f64) -> Self {
        let length = seconds * f64::from(SAMPLE_RATE);
        let before = iter::successors(Some(0.0), |ago| Some(ago + 1.0));
        let until_playing_head = before.take_while(|ago| *ago < length + 2.0);
        let mut moved: VecDeque<_> = until_playing_head.map(|ago| -ago / length).collect();
        moved.make_contiguous().reverse();
        Self {
            speed: Lag::at(1.0 / length),
            moved,
        }
    }

    /// Moves the tape by a sample, and returns how many samples ago the sound that is now at
    /// the playing head was recorded.
    fn play(&mut self, seconds: f64) -> f64 {
        let wanted = 1.0 / (seconds * f64::from(SAMPLE_RATE));
        let speed = self.speed.towards(wanted, INERTIA);
        let now = self.moved[self.moved.len() - 1] + speed;
        self.moved.push_back(now);
        let playing = now - 1.0;
        while self.moved[1] <= playing {
            self.moved.pop_front();
        }
        #[expect(clippy::cast_precision_loss, reason = "it is far below 2^52")]
        let samples = (self.moved.len() - 1) as f64;
        samples - (playing - self.moved[0]) / (self.moved[1] - self.moved[0])
    }
}
