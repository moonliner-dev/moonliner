//! Slow movement.

use std::{
    f64::consts::TAU,
    sync::{Arc, OnceLock},
};

use moonliner_engine::{BLOCK, Control, SAMPLE_RATE, Settings, Time};

use crate::{
    controls::{Pace, named},
    dsp::{BLOCK_TIME, Random, whole},
};

/// A wave that is too slow to hear, and moves something else. This is known as a low-frequency
/// oscillator.
#[derive(Clone)]
pub(super) struct Lfo {
    wave: Wave,
    pace: Pace,
    /// Whether it goes on through the whole song, and doesn't start with each note.
    is_free: bool,
    delay: Control,
    fade: Control,
    phase: Control,
    random: Random,
    /// How often the wave has gone up and down.
    turns: f64,
    /// When the note started.
    note: Time,
    /// The turns since the start of the song at every block. All notes share them, because they
    /// take a while to add up.
    song: Arc<OnceLock<Vec<f64>>>,
}

#[derive(Clone, Copy)]
enum Wave {
    Sine,
    Triangle,
    SawUp,
    SawDown,
    Square,
    /// Jumps to another height with each turn.
    RandomSteps,
    /// Moves to another height in each turn.
    RandomSmooth,
}

impl Lfo {
    pub(super) fn new(settings: &mut Settings<'_>, number: u8, seed: u64) -> Self {
        let part = format!("lfo{number}");
        let named = |name: &str| named(&part, name);
        let wave = settings.choice(
            &named("Shape"),
            "How it moves. The random shapes take another height with each turn, and \
             `randomSmooth` glides there.",
            &[
                ("sine", Wave::Sine),
                ("triangle", Wave::Triangle),
                ("sawUp", Wave::SawUp),
                ("sawDown", Wave::SawDown),
                ("square", Wave::Square),
                ("randomSteps", Wave::RandomSteps),
                ("randomSmooth", Wave::RandomSmooth),
            ],
        );
        let (rate, cycle) = ((4.0, 0.01..=50.0), (960.0, 30.0..=61_440.0));
        let pace = Pace::new(settings, &part, rate, cycle);
        Self {
            wave,
            pace,
            is_free: settings.choice(
                &named("Start"),
                "Whether it starts again with every note, or runs through the whole song. Notes that \
                 are tied to another one don't start it again.",
                &[("note", false), ("song", true)],
            ),
            phase: settings.number(
                &named("Phase"),
                "Where in its shape it starts, where 1 is a whole turn.",
                0.0,
                0.0..=1.0,
            ),
            delay: settings.number(
                &named("DelaySeconds"),
                "How long after the start of a note it begins to move anything, which suits a vibrato.",
                0.0,
                0.0..=20.0,
            ),
            fade: settings.number(
                &named("FadeSeconds"),
                "How long it then takes to move all the way.",
                0.0,
                0.0..=20.0,
            ),
            random: Random::new(seed ^ u64::from(number)),
            turns: 0.0,
            note: 0,
            song: Arc::default(),
        }
    }

    /// Gets ready for a note. No later one starts after `last`.
    pub(super) fn start(&mut self, note: Time, last: Time, random: &mut Random) {
        self.note = note;
        let random = random.split();
        if self.is_free {
            self.turns = self.turns_until(note, last);
        } else {
            self.random = random;
        }
    }

    /// How often the wave has gone up and down since the start of the song.
    fn turns_until(&self, time: Time, last: Time) -> f64 {
        let blocks = self.song.get_or_init(|| {
            let mut turns = 0.0;
            let blocks = (0..=last / BLOCK_TIME).map(|block| {
                let before = turns;
                turns += self.pace.steps(block * BLOCK_TIME).iter().sum::<f64>();
                before
            });
            blocks.collect()
        });
        let block = usize::try_from(time / BLOCK_TIME).unwrap_or(0);
        let rest = usize::try_from(time % BLOCK_TIME).unwrap_or(0);
        let steps = self.pace.steps(time - time % BLOCK_TIME);
        blocks[block] + steps[..rest].iter().sum::<f64>()
    }

    /// The values in the next block, from -1 to 1.
    pub(super) fn values(&mut self, start: Time) -> [f64; BLOCK] {
        let (delay, fade) = (self.delay.values(start), self.fade.values(start));
        let (steps, phase) = (self.pace.steps(start), self.phase.values(start));
        let sample = 1.0 / f64::from(SAMPLE_RATE);
        let mut values = [0.0; BLOCK];
        for ((i, value), now) in values.iter_mut().enumerate().zip(start..) {
            let age = f64::from(now - self.note) * sample;
            // Without a fade, it is there with the first sample.
            let faded = (age + sample - delay[i]) / fade[i].max(sample);
            *value = self.height(self.turns + phase[i]) * faded.clamp(0.0, 1.0);
            self.turns += steps[i];
        }
        values
    }

    /// How high the shape is after some turns.
    fn height(&self, turns: f64) -> f64 {
        let way = turns.fract();
        let random = |ahead: u64| self.random.at(whole(turns) as u64 + ahead);
        match self.wave {
            Wave::Sine => libm::sin(TAU * way),
            Wave::Triangle => 1.0 - 4.0 * ((way + 0.25).fract() - 0.5).abs(),
            Wave::SawUp => 2.0 * way - 1.0,
            Wave::SawDown => 1.0 - 2.0 * way,
            Wave::Square => 1.0_f64.copysign(0.5 - way),
            Wave::RandomSteps => random(0),
            Wave::RandomSmooth => {
                let (from, to) = (random(0), random(1));
                from + (to - from) * way * way * (3.0 - 2.0 * way)
            }
        }
    }
}
