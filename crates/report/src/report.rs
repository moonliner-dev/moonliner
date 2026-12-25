//! What a report says.

use schemars::JsonSchema;
use serde::Serialize;

use crate::remarks::Remark;

/// How much quieter a sound can get in mono before that is a lot, in decibels. Two sides that have
/// nothing in common lose 3 dB, so more than this means that they work against each other.
pub(crate) const MUCH_IN_MONO: f64 = 5.0;

/// What a song sounds like. As text, it is laid out for reading in one go. As JSON, it has more
/// details.
///
/// Levels are in decibels, and all numbers are rounded to a tenth.
#[derive(Clone, Debug, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    /// The name of the song.
    pub title: String,
    /// What is probably wrong with it.
    pub remarks: Vec<Remark>,
    /// The song as a whole.
    pub song: Song,
    /// The named parts of the song. A song without any has a single one.
    pub sections: Vec<Section>,
    /// All tracks and then all buses, in the order of the score.
    pub tracks: Vec<Track>,
    /// Every bar.
    pub bars: Vec<Bar>,
}

/// A stretch of a song.
#[derive(Clone, Copy, Debug, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Place {
    /// The first and the last bar, counted from 1.
    pub bars: [u32; 2],
    /// Where it starts and ends, in seconds.
    pub seconds: [f64; 2],
}

/// A song as a whole.
#[derive(Clone, Debug, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Song {
    /// Where the score ends.
    pub seconds: f64,
    /// When the last sound has faded to less than -60 dB. It is `None` if there is no sound.
    pub silent_from_seconds: Option<f64>,
    /// The loudness in LUFS. It is `None` if the song is silent or shorter than 0.4 seconds.
    pub loudness: Option<f64>,
    /// How far the loudest 3 seconds are above that, and where they are. It is `None` if the song
    /// is shorter than them.
    pub loudest: Option<Loudest>,
    /// The highest level between the samples, where 0 is full level.
    pub true_peak: Option<f64>,
    /// How much quieter the song gets on a single speaker. If nothing is left, it is 100. It is
    /// `None` if the song is silent.
    pub mono_loss: Option<f64>,
    /// The highest sample before the effects and the volume of the master, where 0 is full level.
    pub peak_before_master: Option<f64>,
    /// The bars in which samples go over full level there.
    pub over_full_level: Vec<Place>,
    /// Where the compressors and limiters of the master press a peak most, if they do.
    pub pressed: Option<Pressed>,
}

/// The loudest moment of a song.
#[derive(Clone, Copy, Debug, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Loudest {
    /// How far it is above the average.
    pub above: f64,
    /// Where it is.
    pub at: Place,
}

/// A peak that the master turns down.
#[derive(Clone, Copy, Debug, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Pressed {
    /// How much lower it comes out than it would without compressing and limiting.
    pub by: f64,
    /// Where it is.
    pub at: Place,
}

/// A named part of a song.
#[derive(Clone, Debug, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Section {
    /// Its name in the score.
    pub name: String,
    /// Where it is.
    pub at: Place,
    /// Its loudness in LUFS, quiet moments included. It is `None` if it is silent.
    pub loudness: Option<f64>,
    /// How much of the sound is in each range of frequencies. The ranges are the
    /// [`BANDS`](moonliner_meters::BANDS). It is empty if the section is silent.
    pub tone: Vec<Share>,
    /// The loudness of everything from 300 to 3000 Hz that doesn't come from drums, relative to the
    /// whole mix.
    pub music_mids: Option<f64>,
}

/// How much of a sound is in a range of frequencies.
#[derive(Clone, Copy, Debug, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Share {
    /// The name of the range, such as `low mids`.
    pub range: &'static str,
    /// The level of what is in it, relative to the whole. It is `None` if there is nothing.
    pub level: Option<f64>,
}

/// What a track is for.
#[derive(Clone, Copy, Debug, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Kind {
    /// It plays notes or recordings.
    Music,
    /// It is one of the drums that come with Moonliner. A kick or a cowbell that plays more than
    /// two pitches is music.
    Drums,
    /// It is a bus.
    Bus,
}

/// A track or a bus.
#[derive(Clone, Debug, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Track {
    /// Its id in the score.
    pub id: String,
    /// What it is for.
    pub kind: Kind,
    /// How it does in each section.
    pub sections: Vec<Part>,
    /// How well it can be told from everything else. A bus has none.
    pub clearance: Option<Clearance>,
    /// How much quieter it gets on a single speaker, by itself or through the effects of a bus. If
    /// nothing is left, it is 100. It is `None` if it can't be heard.
    pub mono_loss: Option<f64>,
    /// How far effects that listen to another sound push it down at a typical hit, in decibels.
    /// These can be its own effects or those of a bus that it goes through. It is `None` if there
    /// are none, or if they do nothing.
    pub ducked: Option<f64>,
    /// How far its balance swings to each side, in decibels. At 5, the left is sometimes 5 louder
    /// than the right, and sometimes as much quieter. It is `None` if it can't be heard.
    pub sways: Option<f64>,
    /// How loud its copies come out of buses that get nothing but copies, such as a reverb,
    /// compared to itself. It is `None` if there are none.
    pub echoes: Option<f64>,
}

/// A track in one section.
#[derive(Clone, Debug, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Part {
    /// Whether a note or a clip starts there, or one from before can still be heard.
    pub plays: bool,
    /// Its level relative to the mix, as loudness, where it arrives at the master. The levels
    /// don't count echoes that come from other buses. It is `None` if there is nothing to hear.
    pub level: Option<f64>,
    /// How well it can be told from everything else there.
    pub clearance: Option<Clearance>,
}

/// How well a track can be told from everything that plays at the same time.
///
/// Its own echoes on other buses count neither for it nor against it. Every moment counts by how
/// loud the track is in it.
#[derive(Clone, Debug, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Clearance {
    /// How far it is above everything else in the places where it has its sound, from -30 to 30.
    /// At 0 both are equally loud there.
    pub level: f64,
    /// How loud it is compared to the whole mix, only for the moments in which it sounds.
    pub of_mix: f64,
    /// For how much of its time `level` is less than -10, in percent, where louder moments count
    /// for more. There is little left of the track to notice then.
    pub buried: f64,
    /// The track or the echo that hides it for most of that time.
    pub hidden_by: Option<String>,
}

/// One bar.
#[derive(Clone, Debug, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Bar {
    /// Where it is.
    pub at: Place,
    /// Its loudness in LUFS. It is `None` if it is silent.
    pub loudness: Option<f64>,
    /// The loudness of its sub and bass, which are below 250 Hz, in LUFS.
    pub low_end: Option<f64>,
    /// How many notes and clips start in it.
    pub notes: usize,
    /// How many tracks play in it and are less than 40 dB quieter than the mix.
    pub tracks: usize,
    /// The highest note of these tracks that isn't from a drum, as a MIDI note number.
    pub highest_pitch: Option<f64>,
}

/// Puts places that follow each other together.
pub(crate) fn join(places: impl Iterator<Item = Place>) -> Vec<Place> {
    places.fold(Vec::new(), |mut joined: Vec<Place>, next| {
        match joined.last_mut() {
            Some(place) if place.seconds[1] >= next.seconds[0] => {
                place.bars[1] = next.bars[1];
                place.seconds[1] = next.seconds[1];
            }
            _ => joined.push(next),
        }
        joined
    })
}
