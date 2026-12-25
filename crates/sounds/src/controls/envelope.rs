//! How a sound comes and goes.

use moonliner_engine::{BLOCK, Control, SAMPLE_RATE, Settings, Time, samples};
use moonliner_score::{Problem, objects, read::number};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{Dial, Range, named};
use crate::dsp::{EnvelopeCurve, Memo, whole};

/// The values that the settings of each stage can have, in seconds.
const ATTACK: Range = 0.0..=20.0;
const HOLD: Range = 0.0..=20.0;
const DECAY: Range = 0.001..=20.0;
const RELEASE: Range = 0.002..=20.0;
const SUSTAIN: Range = 0.0..=1.0;
const CURVE: Range = -1.0..=1.0;

/// How a sound comes and goes if a score doesn't change it. Each field is the usual value of the
/// setting with the same name.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[non_exhaustive]
#[serde(
    rename_all = "camelCase",
    deny_unknown_fields,
    remote = "Self",
    default
)]
pub struct UsualEnvelope {
    /// How long the sound takes to rise when a note starts, from 0 to 20 seconds.
    #[schemars(extend("minimum" = ATTACK.start(), "maximum" = ATTACK.end()))]
    #[serde(deserialize_with = "number")]
    pub attack_seconds: f64,
    /// How long it stays at its highest, from 0 to 20 seconds.
    #[schemars(extend("minimum" = HOLD.start(), "maximum" = HOLD.end()))]
    #[serde(deserialize_with = "number")]
    pub hold_seconds: f64,
    /// How long it then takes to fall to the sustain, from 0.001 to 20 seconds.
    #[schemars(extend("minimum" = DECAY.start(), "maximum" = DECAY.end()))]
    #[serde(deserialize_with = "number")]
    pub decay_seconds: f64,
    /// How long it takes to fade after the note is let go, from 0.002 to 20 seconds.
    #[schemars(extend("minimum" = RELEASE.start(), "maximum" = RELEASE.end()))]
    #[serde(deserialize_with = "number")]
    pub release_seconds: f64,
    /// Where it stays for as long as the note is held, from 0 to 1.
    #[schemars(extend("minimum" = SUSTAIN.start(), "maximum" = SUSTAIN.end()))]
    #[serde(deserialize_with = "number")]
    pub sustain: f64,
    /// How the decay and the release fall, from -1 to 1: in a straight line at 0, fast at first
    /// above 0, and fast at the end below 0.
    #[schemars(extend("minimum" = CURVE.start(), "maximum" = CURVE.end()))]
    #[serde(deserialize_with = "number")]
    pub curve: f64,
}

objects!(UsualEnvelope);

impl Default for UsualEnvelope {
    fn default() -> Self {
        Self {
            attack_seconds: 0.0,
            hold_seconds: 0.0,
            decay_seconds: 0.3,
            release_seconds: 0.05,
            sustain: 1.0,
            curve: 0.5,
        }
    }
}

impl UsualEnvelope {
    /// Every value that a score couldn't use either.
    pub(crate) fn problems(&self) -> impl Iterator<Item = Problem> {
        let values = [
            ("attackSeconds", self.attack_seconds, ATTACK),
            ("holdSeconds", self.hold_seconds, HOLD),
            ("decaySeconds", self.decay_seconds, DECAY),
            ("releaseSeconds", self.release_seconds, RELEASE),
            ("sustain", self.sustain, SUSTAIN),
            ("curve", self.curve, CURVE),
        ];
        values.into_iter().filter_map(|(name, value, range)| {
            Problem::out_of_range(&value, &range, || format!("envelope.{name}"))
        })
    }
}

/// Rises when a note starts, falls to a level that it stays at, and fades when the note is let go.
/// This is known as an ADSR envelope, here with a hold after the attack.
#[derive(Clone)]
pub(crate) struct Envelope {
    attack: Control,
    hold: Control,
    decay: Control,
    sustain: Dial,
    release: Control,
    curve: Dial,
    shape: Memo<f64, EnvelopeCurve>,
    /// How far the envelope is. Each whole number is the end of a stage: of the attack, the
    /// hold and the decay.
    progress: f64,
    /// Where the envelope was just before the note was let go.
    held: f64,
}

impl Envelope {
    /// The envelope of a part, which is called `it` in the descriptions.
    pub(crate) fn new(
        settings: &mut Settings<'_>,
        part: &str,
        it: &str,
        usual: &UsualEnvelope,
        shortest_attack: f64,
    ) -> Self {
        let mut number = |name, about: &str, usual, range| {
            settings.number(&named(part, name), about, usual, range)
        };
        let at_once = if shortest_attack > 0.0 {
            ""
        } else {
            " At 0 it is there at once."
        };
        Self {
            attack: number(
                "AttackSeconds",
                &format!("How long {it} takes to rise when a note starts.{at_once}"),
                usual.attack_seconds,
                shortest_attack..=*ATTACK.end(),
            ),
            hold: number(
                "HoldSeconds",
                &format!("How long {it} stays at its highest."),
                usual.hold_seconds,
                HOLD,
            ),
            decay: number(
                "DecaySeconds",
                &format!("How long {it} then takes to fall to the sustain."),
                usual.decay_seconds,
                DECAY,
            ),
            release: number(
                "ReleaseSeconds",
                &format!("How long {it} takes to fade after the note is let go."),
                usual.release_seconds,
                RELEASE,
            ),
            curve: Dial::new(
                settings,
                &named(part, "Curve"),
                "How the decay and the release fall: in a straight line at 0, fast at first \
                 above 0, and fast at the end below 0.",
                usual.curve,
                CURVE,
            ),
            sustain: Dial::new(
                settings,
                &named(part, "Sustain"),
                &format!("Where {it} stays for as long as the note is held. 1 is the highest."),
                usual.sustain,
                SUSTAIN,
            ),
            shape: Memo::new(),
            progress: 0.0,
            held: 0.0,
        }
    }

    /// When the envelope has faded, if the note starts at `start` and is let go at `end`.
    pub(crate) fn over(&self, start: Time, end: Time) -> Time {
        let faded = end + samples(self.release.at(end));
        if self.sustain.range() != (0.0..=0.0) {
            return faded;
        }
        // It never stays anywhere, so it is over with the decay at the latest.
        let stages = [&self.attack, &self.hold, &self.decay];
        let longest: f64 = stages.iter().map(|stage| *stage.range().end()).sum();
        // Each of the three can end up to a sample late.
        faded.min(start + samples(longest) + 3)
    }

    /// The values in the next block, from 0 to 1. `end` is when the note is let go.
    pub(crate) fn values(&mut self, start: Time, end: Time) -> [f64; BLOCK] {
        let (attack, hold) = (self.attack.values(start), self.hold.values(start));
        let (decay, sustain) = (self.decay.values(start), self.sustain.values(start));
        let curve = self.curve.values(start);
        let release = f64::from(samples(self.release.at(end)));
        // Without an attack, even the first sample is at full level.
        if self.progress == 0.0 && attack[0] == 0.0 {
            self.progress = 1.0;
        }
        let mut values = [0.0; BLOCK];
        for ((i, value), now) in values.iter_mut().enumerate().zip(start..) {
            let shape = self.shape.get(curve[i], EnvelopeCurve::new);
            if now >= end {
                let way = (f64::from(now - end) / release).min(1.0);
                *value = self.held * (1.0 - shape.at(way));
                continue;
            }
            let stage = whole(self.progress);
            *value = match stage {
                0 => self.progress,
                1 => 1.0,
                2 => 1.0 + (sustain[i] - 1.0) * shape.at(self.progress - 2.0),
                _ => sustain[i],
            };
            self.held = *value;
            if let Some(seconds) = [attack[i], hold[i], decay[i]].get(stage) {
                let step = 1.0 / (seconds * f64::from(SAMPLE_RATE));
                let stage_end = [1.0, 2.0, 3.0][stage];
                self.progress = (self.progress + step).min(stage_end);
            }
        }
        values
    }
}
