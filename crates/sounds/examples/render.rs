//! Renders a score to a WAV file: `cargo run --example render -- song.json song.wav`

use std::{env, error::Error, fs, process::ExitCode};

use hound::{SampleFormat, WavSpec, WavWriter};
use moonliner_engine::{Recordings, Renderer, SAMPLE_RATE};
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
    let [_, score, wav] = env::args()
        .collect::<Vec<_>>()
        .try_into()
        .map_err(|_| "give the path of a score, and the path of the WAV file to write")?;

    let score = ValidScore::from_json(&fs::read_to_string(score)?)?;
    let renderer = Renderer::new(&score, &moonliner_sounds::library(), &Recordings::new())?;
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
        #[expect(
            clippy::cast_possible_truncation,
            reason = "the file has 32-bit samples"
        )]
        writer.write_sample(sample as f32)?;
    }
    writer.finalize()?;
    Ok(())
}
