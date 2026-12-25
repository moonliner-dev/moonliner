//! Renders a score to a WAV file: `cargo run --example render -- song.json song.wav`
//!
//! The recordings of the score have to be WAV files at 48 kHz. Their paths start at the folder of
//! the score.

use std::{env, error::Error, fs, path::Path, process::ExitCode};

use hound::{SampleFormat, WavReader, WavSpec, WavWriter};
use moonliner_engine::{Recording, Recordings, Renderer, SAMPLE_RATE};
use moonliner_score::ValidScore;

fn main() -> ExitCode {
    match render() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn render() -> Result<(), Box<dyn Error>> {
    let [_, score_path, wav] = env::args()
        .collect::<Vec<_>>()
        .try_into()
        .map_err(|_| "give the path of a score, and the path of the WAV file to write")?;

    let score = ValidScore::from_json(&fs::read_to_string(&score_path)?)?;
    let folder = Path::new(&score_path).parent().unwrap_or(Path::new(""));
    let mut recordings = Recordings::new();
    for recording in &score.recordings {
        let loaded = load(&folder.join(&recording.file))
            .map_err(|error| format!("the recording {} can't be read: {error}", recording.file))?;
        recordings.insert(recording.id.clone(), loaded);
    }

    let renderer = Renderer::new(&score, &moonliner_sounds::library(), &recordings)?;
    let mut writer = WavWriter::create(
        wav,
        WavSpec {
            channels: 2,
            sample_rate: SAMPLE_RATE,
            bits_per_sample: 32,
            sample_format: SampleFormat::Float,
        },
    )?;
    for sample in renderer.until_silent().flatten() {
        writer.write_sample(rounded(sample))?;
    }
    writer.finalize()?;
    Ok(())
}

/// Reads a WAV file with one or two channels. A single one is heard from both speakers.
fn load(path: &Path) -> Result<Recording, Box<dyn Error>> {
    let mut wav = WavReader::open(path)?;
    let spec = wav.spec();
    if spec.sample_rate != SAMPLE_RATE {
        return Err(format!("it has {} Hz, not {SAMPLE_RATE}", spec.sample_rate).into());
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
    match spec.channels {
        1 => Ok(samples.into_iter().map(|sample| [sample; 2]).collect()),
        2 => Ok(samples
            .chunks_exact(2)
            .map(|pair| [pair[0], pair[1]])
            .collect()),
        channels => Err(format!("it has {channels} channels, not 1 or 2").into()),
    }
}

#[expect(clippy::cast_possible_truncation, reason = "files have 32-bit samples")]
fn rounded(sample: f64) -> f32 {
    sample as f32
}
