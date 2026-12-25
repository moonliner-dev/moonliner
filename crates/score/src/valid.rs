//! Reading a score that is safe to play.

use std::ops::Deref;

use serde::Deserialize;
use serde_json::Value;
use serde_path_to_error::{Path, Segment};

use crate::{Problems, Score, Source, VERSION, number::whole_number, routing::mixing_order};

/// A score that has passed every check.
///
/// Its fields can be read like those of a [`Score`], but not changed.
#[derive(Clone, Debug, PartialEq)]
pub struct ValidScore(Score);

/// Why a score can't be used.
#[derive(Debug, thiserror::Error)]
pub enum ScoreError {
    /// The text isn't JSON, or it doesn't have the shape of a score. Reading stops at the
    /// first such problem.
    #[error("the score can't be read: {}{error}", before_colon(.path.as_deref()))]
    Json {
        /// Where the problem is, if it is in one field.
        path: Option<String>,
        /// What is wrong.
        error: serde_json::Error,
    },
    /// The score was written for another version of the format.
    #[error("the score has version {0}, but only version {VERSION} can be read")]
    Version(u32),
    /// The score has the right shape, but some of its values are wrong.
    #[error(transparent)]
    Invalid(#[from] Problems),
}

impl ValidScore {
    /// Reads a score and checks it.
    ///
    /// # Errors
    ///
    /// Returns an error if the text can't be read as a score, if it has another
    /// version, or if any of its values are wrong.
    pub fn from_json(json: &str) -> Result<Self, ScoreError> {
        #[derive(Deserialize)]
        #[serde(expecting = "a score")]
        struct Header {
            #[serde(deserialize_with = "whole_number")]
            version: u32,
        }

        // Another version may have other fields, so this has to come first.
        let Header { version } = read(json)?;
        if version != VERSION {
            return Err(ScoreError::Version(version));
        }
        read::<Score>(json)?.try_into()
    }

    /// Everything that makes sound, in an order in which each comes after all that it gets
    /// sound from.
    #[must_use]
    #[expect(
        clippy::missing_panics_doc,
        reason = "it can't happen, because loops are a problem that was checked for"
    )]
    pub fn mixing_order(&self) -> Vec<Source> {
        mixing_order(self).expect("a valid score has no loops")
    }
}

impl TryFrom<Score> for ValidScore {
    type Error = ScoreError;

    fn try_from(score: Score) -> Result<Self, ScoreError> {
        let problems = score.problems();
        if problems.is_empty() {
            Ok(Self(score))
        } else {
            Err(Problems(problems).into())
        }
    }
}

impl Deref for ValidScore {
    type Target = Score;

    fn deref(&self) -> &Score {
        &self.0
    }
}

fn read<'a, T: Deserialize<'a>>(json: &'a str) -> Result<T, ScoreError> {
    let mut deserializer = serde_json::Deserializer::from_str(json);
    let value = serde_path_to_error::deserialize(&mut deserializer).map_err(|error| {
        let score = serde_json::from_str(json).unwrap_or_default();
        let path = place(error.path(), &score);
        ScoreError::Json {
            // The path is empty or `?` if the problem isn't in any one field.
            path: Some(path).filter(|path| !path.is_empty() && path != "?"),
            error: error.into_inner(),
        }
    })?;
    deserializer
        .end()
        .map_err(|error| ScoreError::Json { path: None, error })?;
    Ok(value)
}

/// A path in a score, with the id of each track, bus or recording that it goes through.
fn place(path: &Path, score: &Value) -> String {
    let mut place = String::new();
    let mut value = Some(score);
    for segment in path {
        value = value.and_then(|value| match segment {
            Segment::Seq { index } => value.get(index),
            Segment::Map { key } => value.get(key),
            _ => None,
        });
        if !(place.is_empty() || matches!(segment, Segment::Seq { .. })) {
            place.push('.');
        }
        place += &segment.to_string();
        let id = value.filter(|_| matches!(segment, Segment::Seq { .. }));
        if let Some(id) = id.and_then(|value| value.get("id")?.as_str()) {
            place = format!("{place} ({id})");
        }
    }
    place
}

fn before_colon(path: Option<&str>) -> String {
    path.map(|path| format!("{path}: ")).unwrap_or_default()
}
