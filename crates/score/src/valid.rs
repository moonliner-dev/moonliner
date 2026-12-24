//! Reading a score that is safe to play.

use std::ops::Deref;

use serde::Deserialize;

use crate::{Problem, Score, VERSION, model::whole_number};

/// The most problems that an error message prints.
const MAX_LISTED: usize = 20;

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
    #[error("the score can't be read: {}{error}", place(.path.as_deref()))]
    Json {
        /// Where the problem is, if it is in one field.
        path: Option<String>,
        /// What is wrong.
        error: serde_json::Error,
    },
    /// The score was written for another version of the format.
    #[error("the score has version {0}, but only version {VERSION} can be read")]
    Version(u32),
    /// The score has the right shape, but some of its values are wrong. This lists all of
    /// them.
    #[error("the score has {} problem(s):\n{}", .0.len(), list(.0))]
    Invalid(Vec<Problem>),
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
}

impl TryFrom<Score> for ValidScore {
    type Error = ScoreError;

    fn try_from(score: Score) -> Result<Self, ScoreError> {
        let problems = score.problems();
        if problems.is_empty() {
            Ok(Self(score))
        } else {
            Err(ScoreError::Invalid(problems))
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
    let value =
        serde_path_to_error::deserialize(&mut deserializer).map_err(|error| ScoreError::Json {
            // The path is `.` or `?` if the problem isn't in any one field.
            path: Some(error.path().to_string()).filter(|path| path != "." && path != "?"),
            error: error.into_inner(),
        })?;
    deserializer
        .end()
        .map_err(|error| ScoreError::Json { path: None, error })?;
    Ok(value)
}

fn place(path: Option<&str>) -> String {
    path.map(|path| format!("{path}: ")).unwrap_or_default()
}

fn list(problems: &[Problem]) -> String {
    let mut lines: Vec<_> = problems
        .iter()
        .take(MAX_LISTED)
        .map(|problem| format!("- {problem}"))
        .collect();
    if problems.len() > MAX_LISTED {
        lines.push(format!("and {} more", problems.len() - MAX_LISTED));
    }
    lines.join("\n")
}
