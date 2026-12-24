//! The data in a score, and the limits on it.

use std::ops::RangeInclusive;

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

/// A whole song.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Score {
    /// The version of the score format. Always 0 for now.
    pub version: u32,
    /// The name of the song.
    pub title: String,
    /// Where the song ends, which is at least 1. Echoes and reverb may ring on after it.
    pub length: Tick,
    /// Every tempo in the song, in order. The first one starts at 0.
    pub tempo: Vec<Tempo>,
    /// Every time signature in the song, in order. The first one starts at 0.
    pub meter: Vec<Meter>,
    /// The named parts of the song, in order.
    pub sections: Vec<Section>,
    /// The parts that play.
    pub tracks: Vec<Track>,
}

/// A tempo, which holds until the next one.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Tempo {
    /// Where the tempo starts.
    pub at: Tick,
    /// Quarter notes per minute, from 20 to 400.
    pub bpm: f64,
}

/// A time signature, which holds until the next one.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Meter {
    /// Where the time signature starts. This must be the start of a bar.
    pub at: Tick,
    /// Beats in a bar, from 1 to 32. This is the 6 in 6/8.
    pub beats: u32,
    /// The note that counts as one beat. This is the 8 in 6/8.
    pub unit: u32,
}

/// A named part of the song, which lasts until the next one.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Section {
    /// Where the section starts.
    pub at: Tick,
    /// A name that no other section has.
    pub name: String,
}

/// One instrument and the notes it plays.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Track {
    /// A name that no other track has, in lowercase letters, digits and single hyphens.
    pub id: String,
    /// The instrument, as `family/name@version`. For example, `bass/round-low@1`.
    pub instrument: String,
    /// The volume of the track, in decibels from -96 to 24. 0 leaves it unchanged.
    pub gain_db: f64,
    /// The place between the speakers: -1 is left, 0 is the middle and 1 is right.
    pub pan: f64,
    /// The notes, ordered by start and then by pitch. No two can share both.
    pub notes: Vec<Note>,
}

/// One note.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Note {
    /// Where the note starts.
    pub at: Tick,
    /// How long the note is held, which is at least 1.
    pub length: Tick,
    /// The MIDI note number from 0 to 127, where 60 is middle C. Fractions fall between
    /// the keys.
    pub pitch: f64,
    /// How hard the note is played, from 0 to 1.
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
