//! The data in a score.
//!
//! The limits are named here. The JSON Schema and the checks both use them.

use std::{collections::BTreeMap, fmt, ops::RangeInclusive};

use schemars::JsonSchema;
use serde::{
    Deserialize, Deserializer, Serialize,
    de::{Error, Unexpected, Visitor},
};

use crate::knob::{Knob, Setting};

/// A point in time or a length, counted in ticks. There are 960 in a quarter note.
pub type Tick = u32;

/// The longest that a song can last, in seconds. An hour of audio takes over a gigabyte of
/// memory, so a much longer song is more likely to be a mistake than a wish.
pub(crate) const MAX_SECONDS: f64 = 3600.0;
pub(crate) const BPM: RangeInclusive<f64> = 20.0..=400.0;
pub(crate) const METER_BEATS: RangeInclusive<u32> = 1..=32;
pub(crate) const METER_UNITS: [u32; 6] = [1, 2, 4, 8, 16, 32];
pub(crate) const GAIN_DB: RangeInclusive<f64> = -96.0..=24.0;
pub(crate) const PAN: RangeInclusive<f64> = -1.0..=1.0;
pub(crate) const BEND: RangeInclusive<f64> = -48.0..=48.0;
pub(crate) const PITCH: RangeInclusive<f64> = 0.0..=127.0;
pub(crate) const VELOCITY: RangeInclusive<f64> = 0.0..=1.0;
pub(crate) const ID: &str = "^[a-z0-9]+(-[a-z0-9]+)*$";
/// Without an owner, the library knows which names there are.
pub(crate) const NAME: &str = "^([^/]*|[a-zA-Z0-9]+(-[a-zA-Z0-9]+)*/[a-zA-Z0-9]+(-[a-zA-Z0-9]+)*)$";

/// The name of the last stop in the mixer, which no track or bus can use as its id.
pub const MASTER: &str = "master";

/// A whole song. Every time in it is a whole number of ticks, unless it says otherwise.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Score {
    /// The version of the score format, which is not the version of Moonliner. Always 1.
    #[schemars(extend("const" = crate::VERSION))]
    #[serde(deserialize_with = "whole_number")]
    pub version: u32,
    /// The name of the song.
    pub title: String,
    /// Where the song ends, in ticks (960 in a quarter note). It is at least 1, and a song
    /// can last an hour at most. Echoes and reverb may ring on after it.
    #[schemars(range(min = 1))]
    #[serde(deserialize_with = "whole_number")]
    pub length: Tick,
    /// Quarter notes per minute, from 20 to 400.
    #[schemars(extend("minimum" = BPM.start(), "maximum" = BPM.end()))]
    pub tempo: Knob,
    /// Every time signature in the song, in order. There is at least 1, and it starts at 0.
    pub meter: Vec<Meter>,
    /// The named parts of the song, in order.
    #[serde(default)]
    pub sections: Vec<Section>,
    /// Moments that something outside the song can line up with, such as a cut in a video.
    #[serde(default)]
    pub markers: Vec<Marker>,
    /// The audio files that the song uses.
    #[serde(default)]
    pub recordings: Vec<Recording>,
    /// The tracks that play notes.
    #[serde(default)]
    pub tracks: Vec<Track>,
    /// The tracks that play recordings.
    #[serde(default)]
    pub audio_tracks: Vec<AudioTrack>,
    /// Places in the mixer where several tracks come together.
    #[serde(default)]
    pub buses: Vec<Bus>,
    /// What happens to the whole mix at the end.
    #[serde(default)]
    pub master: Master,
}

/// A time signature, which holds until the next one.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Meter {
    /// Where the time signature starts, in ticks (960 in a quarter note). This must be the
    /// start of a bar and come before the end of the song.
    #[serde(deserialize_with = "whole_number")]
    pub at: Tick,
    /// Beats in a bar, from 1 to 32. This is the 6 in 6/8.
    #[schemars(range(min = *METER_BEATS.start(), max = *METER_BEATS.end()))]
    #[serde(deserialize_with = "whole_number")]
    pub beats: u32,
    /// The note that counts as one beat. This is the 8 in 6/8.
    #[schemars(extend("enum" = METER_UNITS))]
    #[serde(deserialize_with = "whole_number")]
    pub unit: u32,
}

/// A named part of the song, which lasts until the next one.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Section {
    /// Where the section starts, in ticks (960 in a quarter note). This must come before
    /// the end of the song.
    #[serde(deserialize_with = "whole_number")]
    pub at: Tick,
    /// A name that no other section has. It can't be empty.
    #[schemars(length(min = 1))]
    pub name: String,
}

/// A named moment.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Marker {
    /// The moment, in ticks (960 in a quarter note). It can't be after the end of the song.
    #[serde(deserialize_with = "whole_number")]
    pub at: Tick,
    /// A name that no other marker has. It can't be empty.
    #[schemars(length(min = 1))]
    pub name: String,
}

/// An audio file.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Recording {
    /// A name that no other recording has. It is made of lowercase letters and digits,
    /// with single hyphens only between them.
    #[schemars(regex(pattern = ID))]
    pub id: String,
    /// Where the file is, as a path from the score or as a URL.
    #[schemars(length(min = 1))]
    pub file: String,
}

/// An instrument and the notes it plays.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Track {
    /// A name that no other track or bus has. It is made of lowercase letters and digits,
    /// with single hyphens only between them, and can't be `master`.
    #[schemars(regex(pattern = ID))]
    pub id: String,
    /// What plays the notes.
    pub instrument: Instrument,
    /// The notes, ordered by start and then by pitch. No two can share both.
    pub notes: Vec<Note>,
    /// Where the sound goes from here.
    #[serde(default)]
    pub channel: Channel,
}

/// One note.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Note {
    /// Where the note starts, in ticks (960 in a quarter note).
    #[serde(deserialize_with = "whole_number")]
    pub at: Tick,
    /// How long the note is held, in ticks (960 in a quarter note). It is at least 1, and
    /// the note must finish by the end of the song.
    #[schemars(range(min = 1))]
    #[serde(deserialize_with = "whole_number")]
    pub length: Tick,
    /// The MIDI note number from 0 to 127, where 60 is middle C. Fractions fall between
    /// the keys.
    #[schemars(range(min = *PITCH.start(), max = *PITCH.end()))]
    pub pitch: f64,
    /// How hard the note is played, from 0 to 1.
    #[schemars(range(min = *VELOCITY.start(), max = *VELOCITY.end()))]
    pub velocity: f64,
    /// How far the note slides from its pitch, from -48 to 48 semitones. The keys of a
    /// curve count from the start of the note.
    #[serde(default)]
    #[schemars(extend("minimum" = BEND.start(), "maximum" = BEND.end()))]
    pub bend: Knob,
    /// How much louder or softer the note gets, in decibels from -96 to 24. The keys of a
    /// curve count from the start of the note.
    #[serde(default)]
    #[schemars(extend("minimum" = GAIN_DB.start(), "maximum" = GAIN_DB.end()))]
    pub gain_db: Knob,
}

/// Recordings that play one after the other, or over each other.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AudioTrack {
    /// A name that no other track or bus has. It is made of lowercase letters and digits,
    /// with single hyphens only between them, and can't be `master`.
    #[schemars(regex(pattern = ID))]
    pub id: String,
    /// The pieces of recordings, ordered by start.
    pub clips: Vec<Clip>,
    /// Where the sound goes from here.
    #[serde(default)]
    pub channel: Channel,
}

/// A piece of a recording, played as it was recorded. Where it cuts into the recording, it
/// fades in just before its start and out just before its end, within 2 milliseconds.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Clip {
    /// Where the clip starts, in ticks (960 in a quarter note).
    #[serde(deserialize_with = "whole_number")]
    pub at: Tick,
    /// How long the clip lasts, in ticks (960 in a quarter note). It is at least 1, and the
    /// clip must finish by the end of the song. If the recording ends first, silence
    /// follows.
    #[schemars(range(min = 1))]
    #[serde(deserialize_with = "whole_number")]
    pub length: Tick,
    /// The id of the recording.
    pub recording: String,
    /// How much to leave out at the start of the recording, from 0 to 3600 seconds.
    #[serde(default)]
    #[schemars(range(min = 0, max = MAX_SECONDS))]
    pub skip_seconds: f64,
    /// How much louder or softer the clip gets, in decibels from -96 to 24. The keys of a
    /// curve count from the start of the clip.
    #[serde(default)]
    #[schemars(extend("minimum" = GAIN_DB.start(), "maximum" = GAIN_DB.end()))]
    pub gain_db: Knob,
}

/// Something that makes sound from notes.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Instrument {
    /// The name of an instrument that comes with Moonliner, such as `synth`, or of one by
    /// somebody else, such as `owner/organ`. The names of Moonliner are in camel case, as
    /// everything else that a score is made of.
    #[schemars(regex(pattern = NAME))]
    pub name: String,
    /// The settings that differ from the usual ones. Each instrument has its own. The keys of a
    /// curve count from the start of the song. A setting in hertz moves by ratio: halfway
    /// from 100 to 10000 it is at 1000.
    #[serde(default)]
    pub settings: BTreeMap<String, Setting>,
}

/// Something that changes the sound of a track, a bus or the whole mix.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Effect {
    /// The name of an effect that comes with Moonliner, such as `lowPass`, or of one by
    /// somebody else, such as `owner/crusher`.
    #[schemars(regex(pattern = NAME))]
    pub name: String,
    /// The settings that differ from the usual ones. Each effect has its own. The keys of a curve
    /// count from the start of the song. A setting in hertz moves by ratio: halfway from
    /// 100 to 10000 it is at 1000.
    #[serde(default)]
    pub settings: BTreeMap<String, Setting>,
    /// The id of a track or bus that the effect listens to. A compressor on the bass that
    /// listens to the kick makes room for it, for example. The effect hears it after its
    /// effects and before its volume, so it can be turned down and still be heard here.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(with = "String")]
    pub sidechain: Option<String>,
}

/// The way of a sound through the mixer: first the effects, then volume and pan, and from
/// there to other places. Where a volume or a pan jumps, it fades just before that,
/// within 2 milliseconds, so that it doesn't click.
#[derive(Clone, Debug, Default, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields, default)]
pub struct Channel {
    /// The effects, in the order that the sound goes through them.
    pub effects: Vec<Effect>,
    /// The volume, in decibels from -96 to 24. 0 leaves it unchanged.
    #[schemars(extend("minimum" = GAIN_DB.start(), "maximum" = GAIN_DB.end()))]
    pub gain_db: Knob,
    /// The balance between the speakers, from -1 to 1: at -1 only the left one plays, at 0
    /// nothing changes, and at 1 only the right one plays. The side that is left gets up to 3
    /// decibels louder, so that a sound in the middle keeps its power as it moves.
    #[schemars(extend("minimum" = PAN.start(), "maximum" = PAN.end()))]
    pub pan: Knob,
    /// Buses that get a copy of the sound, such as one with a reverb.
    pub sends: Vec<Send>,
    /// The id of the bus that the sound goes to. Without one it goes to the master.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(with = "String")]
    pub output: Option<String>,
}

/// A copy of a sound, taken after its volume and pan.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Send {
    /// The id of the bus that gets the copy.
    pub to: String,
    /// The volume of the copy, in decibels from -96 to 24.
    #[serde(default)]
    #[schemars(extend("minimum" = GAIN_DB.start(), "maximum" = GAIN_DB.end()))]
    pub gain_db: Knob,
}

/// A place in the mixer where several sounds come together, such as all the drums.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Bus {
    /// A name that no other track or bus has. It is made of lowercase letters and digits,
    /// with single hyphens only between them, and can't be `master`.
    #[schemars(regex(pattern = ID))]
    pub id: String,
    /// Where the sound goes from here.
    #[serde(default)]
    pub channel: Channel,
}

/// The last stop of the whole mix.
#[derive(Clone, Debug, Default, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields, default)]
pub struct Master {
    /// The effects, in the order that the sound goes through them.
    pub effects: Vec<Effect>,
    /// The volume after the effects, in decibels from -96 to 24. 0 leaves it unchanged.
    #[schemars(extend("minimum" = GAIN_DB.start(), "maximum" = GAIN_DB.end()))]
    pub gain_db: Knob,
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

/// Reads a whole number. Without this, the error for a number such as 0.5 would only say
/// "expected u32", which means nothing to someone who writes songs in TypeScript.
pub(crate) fn whole_number<'de, D: Deserializer<'de>>(deserializer: D) -> Result<u32, D::Error> {
    struct WholeNumber;

    impl Visitor<'_> for WholeNumber {
        type Value = u32;

        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(f, "a whole number from 0 to {}", u32::MAX)
        }

        fn visit_u64<E: Error>(self, value: u64) -> Result<u32, E> {
            u32::try_from(value).map_err(|_| E::invalid_value(Unexpected::Unsigned(value), &self))
        }
    }

    deserializer.deserialize_u32(WholeNumber)
}
