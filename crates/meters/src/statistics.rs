//! Summing up many measurements in a few numbers.

/// How far the sound of a track is from its notes, and how much the notes agree.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Deviation {
    /// The error in the middle, once the errors of all notes are sorted. A few odd notes
    /// don't change it.
    pub typical: f64,
    /// How far apart the errors of the middle half of the notes are. The closer it is to
    /// 0, the surer the measurement.
    pub spread: f64,
    /// How many notes were measured.
    pub notes: usize,
}

impl Deviation {
    /// Sums up the errors of some notes, if there are any.
    pub(crate) fn of(mut errors: Vec<f64>) -> Option<Self> {
        errors.sort_by(f64::total_cmp);
        Some(Self {
            typical: percentile(&errors, 50)?,
            spread: percentile(&errors, 75)? - percentile(&errors, 25)?,
            notes: errors.len(),
        })
    }
}

/// The value that a share of some values, in percent, don't go above. The values must be
/// sorted.
pub(crate) fn percentile(sorted: &[f64], percent: usize) -> Option<f64> {
    let last = sorted.len().checked_sub(1)?;
    Some(sorted[(last * percent + 50) / 100])
}

/// The average of some values, if there are any.
pub(crate) fn average(values: &[f64]) -> Option<f64> {
    (!values.is_empty()).then(|| values.iter().sum::<f64>() / number(values.len()))
}

/// A count as a number to calculate with.
pub(crate) fn number(count: usize) -> f64 {
    #[expect(
        clippy::cast_precision_loss,
        reason = "nothing here is counted up to the 53 bits that are exact"
    )]
    {
        count as f64
    }
}

/// A number to count with, without its fraction. Less than 0 becomes 0.
pub(crate) fn whole(number: f64) -> usize {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "the numbers are far below the limit, and the rest is documented"
    )]
    {
        number as usize
    }
}
