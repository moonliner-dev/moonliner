//! What a score says about what its parts are meant to do. The names of tracks and sections are
//! part of this, because nothing else tells a melody from its accompaniment.

use std::iter;

use moonliner_score::{Channel, Knob, Setting, Source, ValidScore};

/// Words in the id of a track that is there to be heard.
const MAIN_PARTS: &[&str] = &[
    "lead", "leads", "melody", "vocal", "vocals", "vox", "voice", "singer", "hook", "theme",
    "topline", "solo",
];

/// Words that mean that a track stays behind another one, or does something else.
const SUPPORT: &[&str] = &[
    "backing",
    "back",
    "background",
    "backup",
    "double",
    "doubles",
    "dub",
    "octave",
    "octaves",
    "harmony",
    "harmonies",
    "support",
    "layer",
    "low",
    "sub",
    "bass",
    "pad",
    "drone",
    "echo",
    "delay",
    "reverb",
    "verb",
    "tail",
    "fx",
    "noise",
    "riser",
    "fill",
    "breath",
    "atmos",
    "counter",
    "adlib",
    "adlibs",
    "chop",
    "chops",
    "ghost",
];

/// Words in the name of a section that is meant to lift the song.
const LIFTS: &[&str] = &["drop", "chorus", "reveal", "climax", "refrain"];

/// Words that mean that it comes before or after such a section, or is meant to be quiet. A solo
/// chorus of a jazz song is something else.
const NO_LIFTS: &[&str] = &[
    "pre",
    "post",
    "before",
    "after",
    "out",
    "outro",
    "intro",
    "to",
    "into",
    "build",
    "break",
    "breakdown",
    "bridge",
    "verse",
    "end",
    "ending",
    "fake",
    "false",
    "anti",
    "half",
    "halftime",
    "quiet",
    "calm",
    "soft",
    "stripped",
    "bare",
    "minimal",
    "acoustic",
    "unplugged",
    "acapella",
    "cappella",
    "solo",
];

/// Words in the name of a section in which a part may well hide, because it only starts or ends.
const EDGES: &[&str] = &["intro", "outro"];

/// Whether a track is meant to be heard above the others.
pub(crate) fn is_main_part(id: &str) -> bool {
    has_word(id, MAIN_PARTS) && !has_word(id, SUPPORT)
}

/// Whether a section is meant to lift the song.
pub(crate) fn is_lift(name: &str) -> bool {
    has_word(name, LIFTS) && !has_word(name, NO_LIFTS)
}

/// Whether a section is the beginning or the end of the song.
pub(crate) fn is_edge(name: &str) -> bool {
    has_word(name, EDGES)
}

/// Whether a name has one of some words in it. Anything but letters separates words.
fn has_word(name: &str, words: &[&str]) -> bool {
    let name = name.to_lowercase();
    let mut parts = name.split(|letter: char| !letter.is_alphabetic());
    parts.any(|part| words.contains(&part))
}

/// Whether an effect listens to a track or to a bus that it goes through. Such a track is often
/// never heard itself.
pub(crate) fn is_listened_to(score: &ValidScore, id: &str) -> bool {
    let sources = score.mixing_order().into_iter();
    let channels = sources.map(|source| &source.channel(score).effects);
    let effects = channels.flatten().chain(&score.master.effects);
    let mut listened: Vec<&str> = effects
        .filter_map(|effect| effect.sidechain.as_deref())
        .collect();
    listened.sort_unstable();
    way(score, id).any(|(id, _)| listened.binary_search(&id).is_ok())
}

/// Whether any volume or setting on the way of a track to the master moves, which can silence it on
/// purpose.
pub(crate) fn is_moving(score: &ValidScore, id: &str) -> bool {
    way(score, id).any(|(_, channel)| {
        let settings = channel
            .effects
            .iter()
            .flat_map(|effect| effect.settings.values());
        let knobs = settings.filter_map(|setting| match setting {
            Setting::Number(knob) => Some(knob),
            Setting::Text(_) => None,
        });
        let mut knobs = knobs.chain([&channel.gain_db]);
        knobs.any(|knob| matches!(knob, Knob::Moving(_)))
    })
}

/// A track and the buses that it goes through, each with its id.
fn way<'a>(score: &'a ValidScore, id: &str) -> impl Iterator<Item = (&'a str, &'a Channel)> {
    let sources = score.mixing_order();
    let find = move |id: &str| -> Option<(&'a str, &'a Channel)> {
        let source = sources
            .iter()
            .find(|source| Source::id(**source, score) == id)?;
        Some((source.id(score), source.channel(score)))
    };
    iter::successors(find(id), move |(_, channel)| {
        find(channel.output.as_deref()?)
    })
}
