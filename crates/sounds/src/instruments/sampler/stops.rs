//! What ends the sound of a recording.

use moonliner_engine::Settings;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// What ends the sound of a recording that doesn't repeat.
#[derive(Clone, Copy, Debug, Default, Deserialize, JsonSchema, PartialEq, Serialize)]
#[non_exhaustive]
#[serde(rename_all = "camelCase")]
pub enum Stops {
    /// The end of the recording, however short the note is. This suits drums.
    ByItself,
    /// The end of the note.
    #[default]
    WithNote,
}

impl Stops {
    pub(super) fn new(settings: &mut Settings<'_>, usual: Self) -> Self {
        let mut options = [("byItself", Self::ByItself), ("withNote", Self::WithNote)];
        // The first one is the usual one.
        options.sort_by_key(|(_, stops)| *stops != usual);
        settings.choice(
            "stops",
            "What ends the sound. `byItself` plays the recording to its end, however short the \
             note is, which suits drums. `withNote` lets it fade when the note ends, which suits \
             chords and melodies. A loop always stops with the note.",
            &options,
        )
    }
}
