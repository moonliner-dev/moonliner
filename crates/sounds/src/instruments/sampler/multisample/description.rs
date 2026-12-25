//! The format of a description.
//!
//! It says the same as the formats that people know, and with their words where it can. See
//! [SFZ](https://sfzformat.com/opcodes/) and [Decent
//! Sampler](https://decentsampler-developers-guide.readthedocs.io/en/stable/the-groups-element.html).

use std::{
    collections::{BTreeMap, BTreeSet},
    fmt,
};

use moonliner_engine::{Recording, Recordings, samples};
use moonliner_score::{
    NAME_RULE, Problem, is_name, objects,
    read::{number, pitch, whole_number},
};
use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, Serialize};

use super::super::{LOOP_CROSSFADE, stops::Stops};
use crate::controls::{Range, UsualEnvelope};

const HIGHEST_KEY: u8 = 127;
const PITCH: Range = 0.0..=127.0;
const SHARE: Range = 0.0..=1.0;
const GAIN_DB: Range = -96.0..=24.0;
const CROSSFADE: Range = 0.0..=10.0;

/// Describes an instrument that is made of many recordings, such as a piano.
///
/// A pack of sounds has this in a JSON file next to its audio files. Every setting that a score can
/// change has the same name here as there.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[non_exhaustive]
#[serde(rename_all = "camelCase", deny_unknown_fields, remote = "Self")]
pub struct Multisample {
    /// The name that a score uses, with that of its owner in front, such as `owner/piano`.
    pub name: String,
    /// What it is, in a sentence that ends with a full stop.
    pub about: String,
    /// How every note comes and goes, unless a score changes it.
    #[serde(default)]
    pub envelope: UsualEnvelope,
    /// What ends the sound of a recording without a loop, unless a score changes it.
    #[serde(default)]
    pub stops: Stops,
    /// How much quieter a soft note is, from 0 to 1, unless a score changes it. At 0 there is
    /// only the difference that the recordings have. At 1 the level is the square of the
    /// velocity.
    #[serde(default = "one")]
    #[schemars(extend("minimum" = SHARE.start(), "maximum" = SHARE.end()))]
    #[serde(deserialize_with = "number")]
    pub velocity_to_level: f64,
    /// How far recordings of soft and hard notes turn into each other, from 0 to 1. At 0.2 it
    /// starts 0.1 below the velocity at which one ends and the other starts, and is over 0.1
    /// above it. This suits strings and winds, which swell while a note is held. Leave it at 0 for
    /// what is struck or plucked, because two strikes of the same string that sound together partly
    /// cancel each other out.
    #[serde(default)]
    #[schemars(extend("minimum" = SHARE.start(), "maximum" = SHARE.end()))]
    #[serde(deserialize_with = "number")]
    pub velocity_crossfade: f64,
    /// The recordings, and which notes play them. There is at least 1. A note plays all that it
    /// fits. A key that has a recording needs one for every velocity and every turn, and all others
    /// are silent.
    pub zones: Vec<Zone>,
}

/// A recording, and which notes play it.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[non_exhaustive]
#[serde(rename_all = "camelCase", deny_unknown_fields, remote = "Self")]
pub struct Zone {
    /// The audio file, as a path from the description.
    #[schemars(length(min = 1))]
    pub file: String,
    /// The pitch that is heard in the recording, as a MIDI note number from 0 to 127. Fractions
    /// tune a recording that is between two keys.
    #[schemars(extend("minimum" = PITCH.start(), "maximum" = PITCH.end()))]
    #[serde(deserialize_with = "pitch")]
    pub root_pitch: f64,
    /// The lowest key that plays it, from 0 to 127. A note between two keys belongs to the
    /// closest.
    #[serde(default)]
    #[schemars(range(max = HIGHEST_KEY))]
    #[serde(deserialize_with = "key")]
    pub lo_key: u8,
    /// The highest key that plays it, from 0 to 127.
    #[serde(default = "highest_key")]
    #[schemars(range(max = HIGHEST_KEY))]
    #[serde(deserialize_with = "key")]
    pub hi_key: u8,
    /// The softest velocity that plays it, from 0 to 1.
    #[serde(default)]
    #[schemars(extend("minimum" = SHARE.start(), "maximum" = SHARE.end()))]
    #[serde(deserialize_with = "number")]
    pub lo_velocity: f64,
    /// The velocity from which it is no longer played, from 0 to 1. At 1, the hardest notes
    /// play it as well.
    #[serde(default = "one")]
    #[schemars(extend("minimum" = SHARE.start(), "maximum" = SHARE.end()))]
    #[serde(deserialize_with = "number")]
    pub hi_velocity: f64,
    /// How many recordings take turns when a key is played again and again, so that no two notes
    /// in a row are the same.
    #[serde(default = "first")]
    #[schemars(range(min = 1))]
    #[serde(deserialize_with = "whole_number")]
    pub seq_length: u32,
    /// Which turn this one has, from 1 to `seqLength`.
    #[serde(default = "first")]
    #[schemars(range(min = 1))]
    #[serde(deserialize_with = "whole_number")]
    pub seq_position: u32,
    /// How much louder it is than it was recorded, in decibels from -96 to 24.
    #[serde(default)]
    #[schemars(extend("minimum" = GAIN_DB.start(), "maximum" = GAIN_DB.end()))]
    #[serde(deserialize_with = "number")]
    pub gain_db: f64,
    /// The part that repeats for as long as the note is held. Without one, the note is over when
    /// the recording is.
    #[serde(default, rename = "loop", skip_serializing_if = "Option::is_none")]
    #[schemars(with = "Loop")]
    pub repeat: Option<Loop>,
    /// When it is played.
    #[serde(default)]
    pub trigger: Trigger,
}

/// The part of a recording that repeats.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[non_exhaustive]
#[serde(rename_all = "camelCase", deny_unknown_fields, remote = "Self")]
pub struct Loop {
    /// Where in the recording the loop starts. It has to be above 0 to be smooth, because the end
    /// of the loop turns into what comes before its start.
    #[serde(deserialize_with = "number")]
    pub start_seconds: f64,
    /// Where in the recording the loop ends, and goes on from its start.
    #[serde(deserialize_with = "number")]
    pub end_seconds: f64,
    /// How long the end takes to turn into the start, from 0 to 10 seconds. It can't be longer
    /// than the loop, or than what comes before the loop in the recording.
    #[serde(default = "loop_crossfade")]
    #[schemars(extend("minimum" = CROSSFADE.start(), "maximum" = CROSSFADE.end()))]
    #[serde(deserialize_with = "number")]
    pub crossfade_seconds: f64,
}

/// What starts a recording.
#[derive(Clone, Copy, Debug, Default, Deserialize, JsonSchema, PartialEq, Serialize)]
#[non_exhaustive]
#[serde(rename_all = "camelCase")]
pub enum Trigger {
    /// The start of a note.
    #[default]
    Attack,
    /// The end of a note, such as the damper that falls back on the string of a piano. It is
    /// played to its end.
    Release,
}

/// Why an instrument can't be made of a description and its recordings.
#[derive(Clone, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub struct MultisampleError {
    /// The name of the instrument.
    pub name: String,
    /// Everything that is wrong, with its place in the description.
    pub problems: Vec<Problem>,
}

objects!(Multisample, Zone, Loop);

impl std::error::Error for MultisampleError {}

impl fmt::Display for MultisampleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} can't be played:", self.name)?;
        for problem in &self.problems {
            write!(f, "\n- {problem}")?;
        }
        Ok(())
    }
}

impl Multisample {
    /// The audio files that have to be loaded, each once and as the description writes them.
    #[must_use]
    pub fn files(&self) -> BTreeSet<&str> {
        self.zones.iter().map(|zone| &*zone.file).collect()
    }

    /// Lists every value that is wrong, and every recording that is missing.
    pub(super) fn problems(&self, recordings: &Recordings) -> Vec<Problem> {
        let mut problems = Vec::new();
        if !(is_name(&self.name) && self.name.contains('/')) {
            problems.push(problem("name", NAME_RULE));
        }
        problems.extend(self.envelope.problems());
        for (name, value) in [
            ("velocityToLevel", self.velocity_to_level),
            ("velocityCrossfade", self.velocity_crossfade),
        ] {
            problems.extend(Problem::out_of_range(&value, &SHARE, || name.to_owned()));
        }
        if self.zones.is_empty() {
            problems.push(problem("zones", "must have at least one zone"));
        }
        for (i, zone) in self.zones.iter().enumerate() {
            zone.check(
                &format!("zones[{i}]"),
                self.velocity_crossfade,
                recordings,
                &mut problems,
            );
        }
        // Zones that are wrong would only leave more keys silent.
        if problems.is_empty() {
            problems.extend(self.silent_keys());
        }
        problems
    }

    /// Lists the keys that have recordings, but not for every velocity and every turn.
    fn silent_keys(&self) -> Vec<Problem> {
        let mut problems: Vec<Problem> = Vec::new();
        let mut before = None;
        for key in 0..=HIGHEST_KEY {
            let silence = self.silence(key);
            // Neighbours mostly lack the same.
            if let Some(silence) = silence.as_ref()
                && before.as_ref() != Some(silence)
            {
                problems.push(problem(
                    "zones",
                    &format!("have nothing for key {key} {silence}"),
                ));
            }
            before = silence;
        }
        problems
    }

    /// The first velocity at which a key plays nothing, if it has any recordings at all.
    fn silence(&self, key: u8) -> Option<String> {
        let zones = self.zones.iter().filter(|zone| {
            zone.trigger == Trigger::Attack && (zone.lo_key..=zone.hi_key).contains(&key)
        });
        let zones: Vec<_> = zones.collect();
        // A gap can only start at 0, or where a recording ends.
        let ends = zones.iter().map(|zone| zone.hi_velocity);
        let mut edges: Vec<_> = ends.filter(|end| *end < 1.0).chain([0.0]).collect();
        edges.sort_by(f64::total_cmp);
        edges.retain(|_| !zones.is_empty());
        edges.into_iter().find_map(|edge| {
            // Which turns are there, for each number of them.
            let mut turns: BTreeMap<u32, BTreeSet<u32>> = BTreeMap::new();
            for zone in &zones {
                // Rounding can put the start of one a hair above the end of another.
                if (zone.lo_velocity - 1e-9..zone.hi_velocity).contains(&edge) {
                    let there = turns.entry(zone.seq_length).or_default();
                    there.insert(zone.seq_position);
                }
            }
            let missing = turns.iter().map(|(&length, there)| {
                let turn = (1..=length).find(|turn| !there.contains(turn))?;
                Some(format!("at velocity {edge} in turn {turn} of {length}"))
            });
            // The key always plays something if a single row of turns is complete.
            let missing = missing.collect::<Option<Vec<_>>>()?;
            let nothing = format!("at velocity {edge}");
            Some(missing.into_iter().next().unwrap_or(nothing))
        })
    }
}

impl Zone {
    fn check(
        &self,
        path: &str,
        crossfade: f64,
        recordings: &Recordings,
        problems: &mut Vec<Problem>,
    ) {
        for (name, value, range) in [
            ("rootPitch", self.root_pitch, PITCH),
            ("loVelocity", self.lo_velocity, SHARE),
            ("hiVelocity", self.hi_velocity, SHARE),
            ("gainDb", self.gain_db, GAIN_DB),
        ] {
            problems.extend(Problem::out_of_range(&value, &range, || {
                format!("{path}.{name}")
            }));
        }
        let mut require = |ok: bool, name: &str, message: &str| {
            if !ok {
                problems.push(problem(&format!("{path}.{name}"), message));
            }
        };
        require(
            (self.lo_key..=HIGHEST_KEY).contains(&self.hi_key),
            "hiKey",
            "must be from loKey to 127",
        );
        require(
            self.lo_velocity < self.hi_velocity,
            "hiVelocity",
            "must be above loVelocity",
        );
        // Three recordings would sound at once, and be too loud together. Rounding can make a zone
        // a hair too narrow.
        require(
            self.hi_velocity - self.lo_velocity > crossfade - 1e-9,
            "hiVelocity",
            "must be further from loVelocity than velocityCrossfade",
        );
        require(
            (1..=self.seq_length).contains(&self.seq_position),
            "seqPosition",
            "must be from 1 to seqLength",
        );
        require(
            self.repeat.is_none() || self.trigger == Trigger::Attack,
            "loop",
            "would never end, because nothing stops what is played when a note ends",
        );
        let recording = recordings.get(&self.file);
        require(recording.is_some(), "file", "isn't loaded");
        if let (Some(repeat), Some(recording)) = (&self.repeat, recording) {
            let [start, end] = repeat.place(recording);
            require(
                repeat.start_seconds >= 0.0 && start < end,
                "loop.startSeconds",
                "must be before endSeconds, and before the end of the recording",
            );
            require(
                CROSSFADE.contains(&repeat.crossfade_seconds),
                "loop.crossfadeSeconds",
                "must be from 0 to 10",
            );
        }
    }
}

impl Loop {
    /// Where the loop starts and ends, in samples.
    pub(super) fn place(&self, recording: &Recording) -> [usize; 2] {
        [self.start_seconds, self.end_seconds].map(|seconds| {
            let place = usize::try_from(samples(seconds)).unwrap_or(0);
            place.min(recording.len())
        })
    }
}

fn problem(path: &str, message: &str) -> Problem {
    Problem {
        path: path.to_owned(),
        message: message.to_owned(),
    }
}

/// Reads the number of a key. The check says what is wrong with one that is too high.
fn key<'de, D: Deserializer<'de>>(deserializer: D) -> Result<u8, D::Error> {
    whole_number(deserializer).map(|key| u8::try_from(key).unwrap_or(u8::MAX))
}

fn one() -> f64 {
    1.0
}

fn first() -> u32 {
    1
}

fn loop_crossfade() -> f64 {
    LOOP_CROSSFADE
}

fn highest_key() -> u8 {
    HIGHEST_KEY
}
