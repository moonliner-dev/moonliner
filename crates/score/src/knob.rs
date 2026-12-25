//! Values that can change during a song.

use std::fmt;

use schemars::JsonSchema;
use serde::{
    Deserialize, Deserializer, Serialize,
    de::{
        Error, IntoDeserializer, MapAccess, SeqAccess, Unexpected, Visitor,
        value::{MapAccessDeserializer, SeqAccessDeserializer},
    },
};

use crate::{
    model::Tick,
    number::{Number, number, whole_number},
    object::objects,
};

/// Straight pieces that stand in for one bezier curve. The difference is far too small to
/// hear.
const PIECES: u8 = 64;

/// A value: either a number, or a curve that it follows.
#[derive(Clone, Debug, JsonSchema, PartialEq, Serialize)]
#[serde(untagged)]
pub enum Knob {
    /// Stays the same.
    Fixed(f64),
    /// Changes.
    Moving(Curve),
}

/// The value of one setting of an instrument or an effect.
#[derive(Clone, Debug, JsonSchema, PartialEq, Serialize)]
#[serde(untagged)]
pub enum Setting {
    /// A knob.
    Number(Knob),
    /// A choice by name, such as a waveform.
    Text(String),
}

/// A value that moves from key to key. It stays at the first key until that key is
/// reached, and at the last one from there on. To have another value until then, start with a key
/// at 0 for it.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields, remote = "Self")]
pub struct Curve {
    /// The values to pass through, in order. There is at least 1. Two keys at the same
    /// tick make the value jump.
    pub keys: Vec<Key>,
}

/// A value at one moment.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields, remote = "Self")]
pub struct Key {
    /// When the value is reached, in ticks (960 in a quarter note).
    #[serde(deserialize_with = "whole_number")]
    pub at: Tick,
    /// The value.
    #[serde(deserialize_with = "number")]
    pub value: f64,
    /// How the value moves from here to the next key.
    #[serde(default)]
    pub ease: Ease,
}

/// How a value moves from one key to the next.
#[derive(Clone, Copy, Debug, Default, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Ease {
    /// In a straight line.
    #[default]
    Linear,
    /// Not at all. It jumps when the next key is reached.
    Hold,
    /// Along a bezier curve, written like `cubic-bezier()` in CSS: x1, y1, x2 and y2, each
    /// from 0 to 1.
    #[serde(untagged)]
    Bezier([f64; 4]),
}

objects!(Curve, Key);

impl Default for Knob {
    fn default() -> Self {
        Self::Fixed(0.0)
    }
}

impl From<f64> for Knob {
    fn from(value: f64) -> Self {
        Self::Fixed(value)
    }
}

impl Knob {
    /// The value as corners of a line that runs straight from each to the next, given as
    /// ticks and heights. Before the first corner and after the last one it is level. A jump
    /// is two corners at the same tick.
    ///
    /// `height` says how high each value is on the scale that the line is drawn on, such as
    /// its logarithm.
    #[must_use]
    pub fn corners(&self, height: impl Fn(f64) -> f64) -> Vec<(f64, f64)> {
        let curve = match self {
            Self::Fixed(value) => return vec![(0.0, height(*value))],
            Self::Moving(curve) => curve,
        };
        let mut corners = Vec::with_capacity(curve.keys.len());
        for (i, key) in curve.keys.iter().enumerate() {
            let (at, from) = (f64::from(key.at), height(key.value));
            corners.push((at, from));
            let Some(next) = curve.keys.get(i + 1) else {
                break;
            };
            match key.ease {
                Ease::Linear => {}
                Ease::Hold => corners.push((f64::from(next.at), from)),
                Ease::Bezier([x1, y1, x2, y2]) => {
                    let ticks = f64::from(next.at) - at;
                    let rise = height(next.value) - from;
                    corners.extend((1..PIECES).map(|piece| {
                        let t = f64::from(piece) / f64::from(PIECES);
                        (
                            at + ticks * bezier(x1, x2, t),
                            from + rise * bezier(y1, y2, t),
                        )
                    }));
                }
            }
        }
        corners
    }
}

/// One coordinate of a cubic bezier curve from 0 to 1 with these control points.
fn bezier(first: f64, second: f64, t: f64) -> f64 {
    let rest = 1.0 - t;
    3.0 * rest * rest * t * first + 3.0 * rest * t * t * second + t * t * t
}

// The readers below are written by hand because the derived ones for a choice of shapes
// can't say where a mistake is.

impl<'de> Deserialize<'de> for Knob {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        match deserializer.deserialize_any(SettingVisitor { allows_text: false })? {
            Setting::Number(knob) => Ok(knob),
            Setting::Text(text) => Err(Error::invalid_type(Unexpected::Str(&text), &A_KNOB)),
        }
    }
}

impl<'de> Deserialize<'de> for Setting {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(SettingVisitor { allows_text: true })
    }
}

const A_KNOB: &str = "a number or a curve such as { \"keys\": [...] }";

struct SettingVisitor {
    allows_text: bool,
}

impl<'de> Visitor<'de> for SettingVisitor {
    type Value = Setting;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(if self.allows_text { "a text, " } else { "" })?;
        f.write_str(A_KNOB)
    }

    fn visit_f64<E: Error>(self, value: f64) -> Result<Setting, E> {
        Ok(Setting::Number(Knob::Fixed(value)))
    }

    fn visit_u64<E: Error>(self, value: u64) -> Result<Setting, E> {
        f64::deserialize(value.into_deserializer()).map(|value| Setting::Number(value.into()))
    }

    fn visit_i64<E: Error>(self, value: i64) -> Result<Setting, E> {
        f64::deserialize(value.into_deserializer()).map(|value| Setting::Number(value.into()))
    }

    fn visit_str<E: Error>(self, text: &str) -> Result<Setting, E> {
        Ok(Setting::Text(text.to_owned()))
    }

    fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Setting, A::Error> {
        Curve::deserialize(MapAccessDeserializer::new(map))
            .map(|curve| Setting::Number(Knob::Moving(curve)))
    }
}

impl<'de> Deserialize<'de> for Ease {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct NameOrBezier;

        impl<'de> Visitor<'de> for NameOrBezier {
            type Value = Ease;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("\"linear\", \"hold\" or four numbers")
            }

            fn visit_str<E: Error>(self, name: &str) -> Result<Ease, E> {
                match name {
                    "linear" => Ok(Ease::Linear),
                    "hold" => Ok(Ease::Hold),
                    _ => Err(E::invalid_value(Unexpected::Str(name), &self)),
                }
            }

            fn visit_seq<A: SeqAccess<'de>>(self, seq: A) -> Result<Ease, A::Error> {
                let points = <[Number; 4]>::deserialize(SeqAccessDeserializer::new(seq))?;
                Ok(Ease::Bezier(points.map(|Number(point)| point)))
            }
        }

        deserializer.deserialize_any(NameOrBezier)
    }
}
