//! What the compressors and limiters of the master do to the mix.

use moonliner_engine::{BLOCK, Block, Library, Recording, Recordings, SILENCE};
use moonliner_score::{Effect, Problems, Setting, Timeline, ValidScore};

use crate::{
    places::Line,
    replay::Replay,
    summary::{db, seconds},
};

/// Blocks that are long enough together for a whole wave of a deep bass, which is 43 milliseconds.
const WAVE: usize = 32;

/// What is quieter than this is too quiet to press, which is -60 dB.
const QUIET: f64 = 0.001;

/// An effect of the master that presses, and where the sound goes in and comes out.
struct Press {
    /// How much louder it makes a quiet sound in decibels, and how much of the sound goes through.
    gain_db: Line,
    mix: Line,
    from: String,
    to: String,
}

/// Finds out how much the compressors and limiters of the master turn down each piece of the mix,
/// compared to a quiet sound. Returns when each piece is over and the decibels. The mix is what
/// goes into the master.
pub(crate) fn pressed(
    score: &ValidScore,
    library: &Library,
    recordings: &Recordings,
    mix: &[[f32; 2]],
) -> Result<Vec<(usize, f64)>, Problems> {
    let effects = &score.master.effects;
    if !effects.iter().any(|effect| gain_setting(effect).is_some()) {
        return Ok(Vec::new());
    }
    // Each effect gets a bus of its own, so that the sound can be heard between them.
    let timeline = Timeline::new(score);
    let mix = Recording::from(mix);
    let mut replay = Replay::new(score, library, recordings, mix, effects.iter());
    let mut buses = Vec::new();
    for effect in effects.iter().rev() {
        buses.insert(0, replay.bus(effect.clone(), buses.first().cloned()));
    }
    buses.insert(0, replay.play(Vec::new(), buses.first().cloned()));
    let presses = effects
        .iter()
        .zip(buses.windows(2))
        .filter_map(|(effect, way)| {
            let gain = gain_setting(effect)?;
            Some(Press {
                gain_db: line(effect, gain, 0.0, &timeline),
                mix: line(effect, "mix", 1.0, &timeline),
                from: way[0].clone(),
                to: way[1].clone(),
            })
        });
    let presses: Vec<_> = presses.collect();

    let mut renderer = replay.renderer()?;
    let mut waves = Vec::new();
    let mut end = 0;
    loop {
        let mut peaks = vec![[0.0_f64; 2]; presses.len()];
        let mut blocks = 0;
        while blocks < WAVE && renderer.next().is_some() {
            blocks += 1;
            for (peaks, press) in peaks.iter_mut().zip(&presses) {
                for (highest, id) in peaks.iter_mut().zip([&press.from, &press.to]) {
                    *highest = highest.max(peak(renderer.source(id).unwrap_or(&SILENCE)));
                }
            }
        }
        if blocks == 0 {
            return Ok(waves);
        }
        end += blocks * BLOCK;
        let presses = presses
            .iter()
            .zip(peaks)
            .filter(|(_, [from, to])| from.min(*to) > QUIET);
        let by = presses.map(|(press, [from, to])| press.gain_db(seconds(end)) - db(to / from));
        waves.push((end, by.sum()));
    }
}

impl Press {
    fn gain_db(&self, seconds: f64) -> f64 {
        let mix = self.mix.at(seconds);
        db(1.0 - mix + mix * libm::exp10(self.gain_db.at(seconds) / 20.0))
    }
}

/// The setting with which a compressor or a limiter makes everything louder.
fn gain_setting(effect: &Effect) -> Option<&'static str> {
    match effect.name.as_str() {
        "limiter" => Some("gainDb"),
        "compressor" => Some("makeUpDb"),
        _ => None,
    }
}

fn line(effect: &Effect, name: &str, usual: f64, timeline: &Timeline) -> Line {
    match effect.settings.get(name) {
        Some(Setting::Number(knob)) => Line::new(knob, timeline),
        _ => Line::new(&usual.into(), timeline),
    }
}

/// The highest level that either speaker reaches.
pub(crate) fn peak(block: &Block) -> f64 {
    let samples = block.iter().flatten();
    samples.fold(0.0, |peak, sample| sample.abs().max(peak))
}
