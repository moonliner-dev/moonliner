//! What the master does to the mix, as far as the score tells.

use moonliner_score::{Effect, Setting, Timeline, ValidScore};

use crate::places::Line;

/// The volume of a master that has nothing but compressors and limiters. Anything they take away on
/// top of it is what they press. With any other effect, there is no telling one from the other.
pub(crate) struct Master {
    fader_db: Line,
    presses: Vec<Press>,
}

/// A compressor or a limiter: how much louder it makes a quiet sound, and how much of the sound
/// goes through it.
struct Press {
    gain_db: Line,
    mix: Line,
}

impl Master {
    pub(crate) fn new(score: &ValidScore, timeline: &Timeline) -> Option<Self> {
        let press = |effect: &Effect| {
            let gain = match effect.name.as_str() {
                "limiter" => "gainDb",
                "compressor" => "makeUpDb",
                _ => return None,
            };
            let line = |name: &str, usual: f64| match effect.settings.get(name) {
                Some(Setting::Number(knob)) => Line::new(knob, timeline),
                _ => Line::new(&usual.into(), timeline),
            };
            Some(Press {
                gain_db: line(gain, 0.0),
                mix: line("mix", 1.0),
            })
        };
        let presses: Option<Vec<_>> = score.master.effects.iter().map(press).collect();
        presses
            .filter(|presses| !presses.is_empty())
            .map(|presses| Self {
                fader_db: Line::new(&score.master.gain_db, timeline),
                presses,
            })
    }

    /// How much louder a quiet sound gets.
    pub(crate) fn gain_db(&self, seconds: f64) -> f64 {
        let presses = self.presses.iter().map(|press| {
            let (gain, mix) = (press.gain_db.at(seconds), press.mix.at(seconds));
            20.0 * libm::log10(1.0 - mix + mix * libm::exp10(gain / 20.0))
        });
        self.fader_db.at(seconds) + presses.sum::<f64>()
    }
}
