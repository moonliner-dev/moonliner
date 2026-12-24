//! The data in a score.
//!
//! The limits are named here. The JSON Schema and the checks both use them.

use std::ops::RangeInclusive;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// A point in time or a length, counted in ticks. There are 960 in a quarter note.
pub type Tick = u32;

pub(crate) const BPM: RangeInclusive<f64> = 20.0..=400.0;
pub(crate) const METER_BEATS: RangeInclusive<u32> = 1..=32;
pub(crate) const METER_UNITS: [u32; 6] = [1, 2, 4, 8, 16, 32];
pub(crate) const GAIN_DB: RangeInclusive<f64> = -96.0..=24.0;
pub(crate) const PAN: RangeInclusive<f64> = -1.0..=1.0;
pub(crate) const PITCH: RangeInclusive<f64> = 0.0..=127.0;
pub(crate) const VELOCITY: RangeInclusive<f64> = 0.0..=1.0;
pub(crate) const TRACK_ID: &str = "^[a-z0-9]+(-[a-z0-9]+)*$";
pub(crate) const INSTRUMENT: &str = "^[a-z0-9]+(-[a-z0-9]+)*/[a-z0-9]+(-[a-z0-9]+)*@[1-9][0-9]*$";

/// A whole song. Every time in it is a whole number of ticks.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Score {
    /// The version of the score format. Always 0 for now.
    #[schemars(extend("const" = crate::VERSION))]
    pub version: u32,
    /// The name of the song.
    pub title: String,
    /// Where the song ends, in ticks (960 in a quarter note). It is at least 1. Echoes and
    /// reverb may ring on after it.
    #[schemars(range(min = 1))]
    pub length: Tick,
    /// Every tempo in the song, in order. The first one starts at 0.
    #[schemars(length(min = 1))]
    pub tempo: Vec<Tempo>,
    /// Every time signature in the song, in order. The first one starts at 0.
    #[schemars(length(min = 1))]
    pub meter: Vec<Meter>,
    /// The named parts of the song, in order.
    pub sections: Vec<Section>,
    /// The parts that play.
    pub tracks: Vec<Track>,
}

/// A tempo, which holds until the next one.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Tempo {
    /// Where the tempo starts, in ticks (960 in a quarter note). This must come before the
    /// end of the song.
    pub at: Tick,
    /// Quarter notes per minute, from 20 to 400.
    #[schemars(range(min = *BPM.start(), max = *BPM.end()))]
    pub bpm: f64,
}

/// A time signature, which holds until the next one.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Meter {
    /// Where the time signature starts, in ticks (960 in a quarter note). This must be the
    /// start of a bar and come before the end of the song.
    pub at: Tick,
    /// Beats in a bar, from 1 to 32. This is the 6 in 6/8.
    #[schemars(range(min = *METER_BEATS.start(), max = *METER_BEATS.end()))]
    pub beats: u32,
    /// The note that counts as one beat. This is the 8 in 6/8.
    #[schemars(extend("enum" = METER_UNITS))]
    pub unit: u32,
}

/// A named part of the song, which lasts until the next one.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Section {
    /// Where the section starts, in ticks (960 in a quarter note). This must come before
    /// the end of the song.
    pub at: Tick,
    /// A name that no other section has. It can't be empty.
    #[schemars(length(min = 1))]
    pub name: String,
}

/// One instrument and the notes it plays.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Track {
    /// A name that no other track has, in lowercase letters, digits and single hyphens.
    #[schemars(regex(pattern = TRACK_ID))]
    pub id: String,
    /// The instrument, as `family/name@version`. For example, `bass/round-low@1`.
    #[schemars(regex(pattern = INSTRUMENT))]
    pub instrument: String,
    /// The volume of the track, in decibels from -96 to 24. 0 leaves it unchanged.
    #[schemars(range(min = *GAIN_DB.start(), max = *GAIN_DB.end()))]
    pub gain_db: f64,
    /// The place between the speakers: -1 is left, 0 is the middle and 1 is right.
    #[schemars(range(min = *PAN.start(), max = *PAN.end()))]
    pub pan: f64,
    /// The notes, ordered by start and then by pitch. No two can share both.
    pub notes: Vec<Note>,
}

/// One note.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Note {
    /// Where the note starts, in ticks (960 in a quarter note).
    pub at: Tick,
    /// How long the note is held, in ticks (960 in a quarter note). It is at least 1, and
    /// the note must finish by the end of the song.
    #[schemars(range(min = 1))]
    pub length: Tick,
    /// The MIDI note number from 0 to 127, where 60 is middle C. Fractions fall between
    /// the keys.
    #[schemars(range(min = *PITCH.start(), max = *PITCH.end()))]
    pub pitch: f64,
    /// How hard the note is played, from 0 to 1.
    #[schemars(range(min = *VELOCITY.start(), max = *VELOCITY.end()))]
    pub velocity: f64,
}

impl Meter {
    /// Ticks in one beat of this time signature.
    pub(crate) fn ticks_per_beat(&self) -> Tick {
        crate::TICKS_PER_QUARTER * 4 / self.unit
    }

    /// Ticks in one bar of this time signature.
    pub(crate) fn ticks_per_bar(&self) -> Tick {
        self.beats * self.ticks_per_beat()
    }
}
