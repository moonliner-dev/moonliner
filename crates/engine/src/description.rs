//! What there is to know about an instrument or an effect without hearing it.

use schemars::JsonSchema;
use serde::Serialize;

/// Describes an instrument or an effect of a [`Library`](crate::Library), for people and for
/// tools such as editors.
#[derive(Clone, Debug, JsonSchema, PartialEq, Serialize)]
#[non_exhaustive]
#[serde(rename_all = "camelCase")]
pub struct Description {
    /// The name that a score uses.
    pub name: String,
    /// What it is or does, in a sentence.
    pub about: String,
    /// Everything that a score can set.
    pub settings: Vec<SettingDescription>,
    /// Whether it can listen to another sound. Only an effect can.
    pub takes_sidechain: bool,
    /// Whether it has to be given another sound to listen to.
    pub needs_sidechain: bool,
}

/// Describes a setting of an instrument or an effect.
#[derive(Clone, Debug, JsonSchema, PartialEq, Serialize)]
#[non_exhaustive]
#[serde(rename_all = "camelCase")]
pub struct SettingDescription {
    /// The name that a score uses.
    pub name: String,
    /// What the setting does, in a sentence.
    pub about: String,
    /// What it can be set to.
    pub values: Values,
}

/// The values that a setting can have.
#[derive(Clone, Debug, JsonSchema, PartialEq, Serialize)]
#[non_exhaustive]
#[serde(
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    tag = "kind"
)]
pub enum Values {
    /// Any number in a range.
    #[non_exhaustive]
    Number {
        /// The value if the score gives none.
        usual: f64,
        /// The lowest value.
        lowest: f64,
        /// The highest value.
        highest: f64,
        /// How the value goes from one key of a curve to the next.
        moves: Moves,
    },
    /// One of several names.
    Choice {
        /// The names. The first is the value if the score gives none.
        options: Vec<String>,
    },
    /// The id of a recording in the score. There has to be one.
    Recording,
}

/// How a number moves along a curve. The easing of a key bends the way, but not the scale.
#[derive(Clone, Copy, Debug, Eq, JsonSchema, PartialEq, Serialize)]
#[non_exhaustive]
#[serde(rename_all = "camelCase")]
pub enum Moves {
    /// By the same amount in the same time.
    Evenly,
    /// By the same ratio in the same time. Halfway from 100 to 10,000 it is at 1000.
    ByRatio,
    /// Evenly as a number of ticks, which last shorter or longer as the tempo changes.
    InTicks,
    /// Not at all. It stays the same for the whole song.
    Never,
}
