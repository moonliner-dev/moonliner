//! Renders a score to a WAV file: `cargo run --release --example render -- song.json song.wav`
//!
//! Without `--release`, it takes more than ten times as long.
//!
//! The recordings of the score have to be WAV files. Their paths start at the folder of the score.

use std::{env, error::Error, fs, path::Path, process::ExitCode};

use hound::{SampleFormat, WavSpec, WavWriter};
use moonliner_engine::{Recording, Recordings, Renderer, SAMPLE_RATE};
use moonliner_player::read_wav;
use moonliner_score::{Timeline, ValidScore};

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

    let json = fs::read_to_string(&score_path)
        .map_err(|error| format!("{score_path} can't be read: {error}"))?;
    let score = ValidScore::from_json(&json)?;
    let folder = Path::new(&score_path).parent().unwrap_or(Path::new(""));
    let mut recordings = Recordings::new();
    for recording in &score.recordings {
        let loaded = load(&folder.join(&recording.file)).map_err(|error| {
            format!("the recording {} can't be played: {error}", recording.file)
        })?;
        recordings.insert(recording.id.clone(), loaded);
    }

    let renderer = Renderer::new(&score, &moonliner_sounds::library(), &recordings)?;
    let spec = WavSpec {
        channels: 2,
        sample_rate: SAMPLE_RATE,
        bits_per_sample: 32,
        sample_format: SampleFormat::Float,
    };
    let mut writer = WavWriter::create(&wav, spec)
        .map_err(|error| format!("{wav} can't be written: {error}"))?;
    let length = Timeline::new(&score).seconds(score.length);
    let mut frames = 0_u32;
    for frame in renderer.until_silent() {
        for sample in frame {
            writer.write_sample(rounded(sample))?;
        }
        frames += 1;
        if frames.is_multiple_of(SAMPLE_RATE) {
            // This stays on one line, and the sound can go on for longer than the song.
            eprint!("\r{} s of {length:.0} s", frames / SAMPLE_RATE);
        }
    }
    eprintln!("\r{wav} is finished");
    writer.finalize()?;
    Ok(())
}

fn load(path: &Path) -> Result<Recording, Box<dyn Error>> {
    Ok(read_wav(&fs::read(path)?)?)
}

#[expect(clippy::cast_possible_truncation, reason = "files have 32-bit samples")]
fn rounded(sample: f64) -> f32 {
    sample as f32
}
