//! Reading WAV files.

use std::{io::Cursor, ops::RangeInclusive};

use hound::{SampleFormat, WavReader};
use moonliner_engine::Recording;

use crate::resampling::resampled;

/// The sample rates that recordings come in, from telephones to the best studios.
const RATES: RangeInclusive<u32> = 8_000..=384_000;

/// Why a WAV file can't be played.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum WavError {
    /// It is another kind of file, or it is broken.
    #[error(
        "it can't be read as a WAV file: {0}. Other files have to be turned into one first, such \
         as with `ffmpeg -i sound.mp3 sound.wav`"
    )]
    Unreadable(#[from] hound::Error),
    /// It has this many channels.
    #[error("it has {0} channels, but must have 1 or 2")]
    Channels(u16),
    /// It has this many samples in a second.
    #[error("it has {0} Hz, but must have from {lowest} to {highest}", lowest = RATES.start(), highest = RATES.end())]
    Rate(u32),
    /// Some of its samples are infinite or not a number, which would spoil the whole song.
    #[error("some of its samples aren't numbers")]
    NotANumber,
}

/// Reads the bytes of a WAV file with one or two channels and any usual sample rate. A single
/// channel is heard from both speakers.
///
/// # Errors
///
/// Returns why the file can't be played. The message doesn't say which file it was.
pub fn read_wav(file: &[u8]) -> Result<Recording, WavError> {
    let mut wav = WavReader::new(Cursor::new(file))?;
    let spec = wav.spec();
    if !RATES.contains(&spec.sample_rate) {
        return Err(WavError::Rate(spec.sample_rate));
    }
    let samples: Vec<f32> = match spec.sample_format {
        SampleFormat::Float => wav.samples().collect::<Result<_, _>>()?,
        SampleFormat::Int => {
            let full = f64::from(1_u32 << (spec.bits_per_sample - 1));
            let samples = wav.samples::<i32>();
            samples
                .map(|sample| Ok(rounded(f64::from(sample?) / full)))
                .collect::<Result<_, hound::Error>>()?
        }
    };
    if !samples.iter().all(|sample| sample.is_finite()) {
        return Err(WavError::NotANumber);
    }
    let frames = match spec.channels {
        1 => samples.into_iter().map(|sample| [sample; 2]).collect(),
        2 => samples.as_chunks().0.to_vec(),
        channels => return Err(WavError::Channels(channels)),
    };
    Ok(resampled(frames, spec.sample_rate))
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "recordings have 32-bit samples"
)]
pub(crate) fn rounded(sample: f64) -> f32 {
    sample as f32
}
