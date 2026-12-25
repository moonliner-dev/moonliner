//! How far each sound is pushed down by effects that listen to another one.

use std::mem;

use moonliner_engine::{Library, Recording, Recordings, Renderer, samples};
use moonliner_score::{Problems, Timeline, ValidScore};

use crate::{ears::Piece, mixer::Mixer, replay::Replay, summary::number};

/// A dip that is less deep than this can't be heard, in decibels.
const SHALLOW: f64 = 0.5;

/// The lowest gain that counts, in decibels.
const SILENT: f64 = -60.0;

/// Sends a steady signal through the sidechained effects of each strip, next to the song. What
/// comes out is how much they turn the sound down.
pub(crate) struct Ducking {
    renderer: Option<Renderer>,
    /// The id of the steady signal of each strip that has such effects.
    signals: Vec<Option<String>>,
    /// The energy of each signal in the current piece.
    energies: Vec<f64>,
    /// How many pieces the signals still last for.
    left: usize,
}

impl Ducking {
    pub(crate) fn new(
        score: &ValidScore,
        library: &Library,
        recordings: &Recordings,
        mixer: &Mixer,
    ) -> Result<Self, Problems> {
        let effects_of = |strip: usize| {
            let effects = mixer.strips()[strip].source.channel(score).effects.iter();
            effects.filter(|effect| effect.sidechain.is_some())
        };
        let strips = 0..mixer.strips().len();
        let mut ducking = Self {
            renderer: None,
            signals: vec![None; strips.len()],
            energies: vec![0.0; strips.len()],
            left: 0,
        };
        if strips
            .clone()
            .all(|strip| effects_of(strip).next().is_none())
        {
            return Ok(ducking);
        }
        let seconds = Timeline::new(score).seconds(score.length);
        let length = usize::try_from(samples(seconds)).unwrap_or(0);
        let steady = Recording::from(vec![[1.0; 2]; length]);
        let effects = strips.clone().flat_map(effects_of);
        let mut replay = Replay::new(score, library, recordings, steady, effects);
        for strip in strips {
            let effects: Vec<_> = effects_of(strip).cloned().collect();
            if !effects.is_empty() {
                ducking.signals[strip] = Some(replay.play(effects, None));
            }
        }
        ducking.renderer = Some(replay.renderer()?);
        ducking.left = length / Piece::FRAMES;
        Ok(ducking)
    }

    /// Goes on by one block.
    pub(crate) fn next(&mut self) {
        let Some(renderer) = &mut self.renderer else {
            return;
        };
        renderer.next();
        for (signal, sum) in self.signals.iter().zip(&mut self.energies) {
            let block = signal.as_ref().and_then(|id| renderer.source(id));
            let samples = block.into_iter().flatten().flatten();
            *sum += samples.map(|sample| sample * sample).sum::<f64>();
        }
    }

    /// The gain of each strip in the piece that is over, in decibels. After the song it counts as
    /// 0, because the signals end with it.
    pub(crate) fn finish_piece(&mut self) -> Vec<f64> {
        let is_over = self.left == 0;
        self.left = self.left.saturating_sub(1);
        let gains = self
            .signals
            .iter()
            .zip(&mut self.energies)
            .map(|(signal, sum)| {
                let energy = mem::take(sum);
                if signal.is_none() || is_over {
                    return 0.0;
                }
                // Both sides of the signal are at full level.
                let gain = 10.0 * libm::log10(energy / (2.0 * number(Piece::FRAMES)));
                gain.max(SILENT)
            });
        gains.collect()
    }
}

/// A moment at which a gain goes down and comes back.
pub(crate) struct Dip {
    pub(crate) depth: f64,
    /// Where the gain is highest before it, and where after it.
    pub(crate) start: usize,
    pub(crate) end: usize,
}

/// Finds every dip in a gain in decibels.
pub(crate) fn dips(gains: &[f64]) -> Vec<Dip> {
    let mut dips: Vec<Dip> = Vec::new();
    let (mut high, mut low) = (0, 0);
    for (now, &gain) in gains.iter().enumerate() {
        let depth = gains[high] - gains[low];
        if depth >= SHALLOW && gain >= gains[low] + SHALLOW {
            // It is on its way back, so this dip is over.
            dips.push(Dip {
                depth,
                start: high,
                end: now,
            });
            (high, low) = (now, now);
        } else if gain >= gains[high] {
            (high, low) = (now, now);
            if let Some(dip) = dips.last_mut() {
                dip.end = now;
            }
        } else if gain < gains[low] {
            low = now;
        }
    }
    dips
}
