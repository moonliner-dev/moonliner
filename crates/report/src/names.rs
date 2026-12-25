//! What the names in a score say about the parts of a song, because nothing else does.

/// Words in the id of a track that is there to be heard.
const MAIN_PARTS: [&str; 9] = [
    "lead", "melody", "vocal", "vocals", "voice", "hook", "theme", "topline", "solo",
];

/// Words that mean that a track stays behind another one, or does something else.
const SUPPORT: [&str; 29] = [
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
    "reverb",
    "tail",
    "fx",
    "noise",
    "counter",
    "adlib",
    "adlibs",
    "chop",
    "chops",
    "ghost",
];

/// Words in the name of a section that is meant to lift the song.
const LIFTS: [&str; 5] = ["drop", "chorus", "reveal", "climax", "refrain"];

/// Words that mean that it comes before or after such a section, or is meant to be quiet. A solo
/// chorus of a jazz song is something else.
const NO_LIFTS: [&str; 19] = [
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
    "end",
    "ending",
    "fake",
    "quiet",
    "soft",
    "stripped",
    "solo",
];

/// Whether a track is meant to be heard above the others.
pub(crate) fn is_main_part(id: &str) -> bool {
    has_word(id, &MAIN_PARTS) && !has_word(id, &SUPPORT)
}

/// Whether a section is meant to lift the song.
pub(crate) fn is_lift(name: &str) -> bool {
    has_word(name, &LIFTS) && !has_word(name, &NO_LIFTS)
}

/// Whether a name has one of some words in it. Anything but letters separates words.
fn has_word(name: &str, words: &[&str]) -> bool {
    let name = name.to_lowercase();
    let mut parts = name.split(|letter: char| !letter.is_alphabetic());
    parts.any(|part| words.contains(&part))
}
