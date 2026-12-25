//! Reading numbers. The errors that serde has for them would say "expected u32" or "expected f64",
//! which means nothing to someone who writes songs in TypeScript.

use std::fmt;

use serde::{
    Deserialize, Deserializer,
    de::{Error, IntoDeserializer, Unexpected, Visitor},
};

/// Reads a whole number, which can also be written as `960.0`. Python does so after a division, and
/// to JSON Schema it is an integer as well.
///
/// # Errors
///
/// Returns an error for anything else, such as 0.5 or a text.
pub fn whole_number<'de, D: Deserializer<'de>>(deserializer: D) -> Result<u32, D::Error> {
    struct WholeNumber;

    impl Visitor<'_> for WholeNumber {
        type Value = u32;

        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(f, "a whole number from 0 to {}", u32::MAX)
        }

        fn visit_u64<E: Error>(self, value: u64) -> Result<u32, E> {
            u32::try_from(value).map_err(|_| E::invalid_value(Unexpected::Unsigned(value), &self))
        }

        fn visit_f64<E: Error>(self, value: f64) -> Result<u32, E> {
            if value.fract() == 0.0 && (0.0..=u32::MAX.into()).contains(&value) {
                #[expect(
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss,
                    reason = "it is whole and in range"
                )]
                return Ok(value as u32);
            }
            Err(E::invalid_type(Unexpected::Float(value), &self))
        }
    }

    deserializer.deserialize_u32(WholeNumber)
}

/// Reads any number.
///
/// # Errors
///
/// Returns an error for anything else, such as a text.
pub fn number<'de, D: Deserializer<'de>>(deserializer: D) -> Result<f64, D::Error> {
    deserializer.deserialize_f64(NumberVisitor("a number"))
}

/// Reads the pitch of a note.
///
/// # Errors
///
/// Returns an error for anything but a number, such as the name of a note.
pub fn pitch<'de, D: Deserializer<'de>>(deserializer: D) -> Result<f64, D::Error> {
    deserializer.deserialize_f64(NumberVisitor("a MIDI note number such as 60"))
}

/// A number in a list.
#[derive(Deserialize)]
pub(crate) struct Number(#[serde(deserialize_with = "number")] pub(crate) f64);

/// Reads a number, and knows what to call it.
struct NumberVisitor(&'static str);

impl Visitor<'_> for NumberVisitor {
    type Value = f64;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }

    fn visit_f64<E: Error>(self, value: f64) -> Result<f64, E> {
        Ok(value)
    }

    fn visit_u64<E: Error>(self, value: u64) -> Result<f64, E> {
        f64::deserialize(value.into_deserializer())
    }

    fn visit_i64<E: Error>(self, value: i64) -> Result<f64, E> {
        f64::deserialize(value.into_deserializer())
    }
}
