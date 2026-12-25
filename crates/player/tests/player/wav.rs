//! Reading WAV files. Those here are written by another library, as any tool would write them.

use std::{f64::consts::TAU, io::Cursor};

use hound::{SampleFormat, WavSpec, WavWriter};
use moonliner_player::read_wav;

const FLOAT: WavSpec = WavSpec {
    channels: 2,
    sample_rate: 48_000,
    bits_per_sample: 32,
    sample_format: SampleFormat::Float,
};

fn wav<T: hound::Sample>(spec: WavSpec, samples: impl IntoIterator<Item = T>) -> Vec<u8> {
    let mut file = Cursor::new(Vec::new());
    let mut writer = WavWriter::new(&mut file, spec).expect("the file can be written");
    for sample in samples {
        writer.write_sample(sample).expect("the sample fits");
    }
    writer.finalize().expect("the file is whole");
    file.into_inner()
}

/// A second of a tone, at any sample rate.
#[expect(clippy::cast_possible_truncation, reason = "files have 32-bit samples")]
fn tone(hertz: f64, rate: u32) -> Vec<f32> {
    let turns = (0..rate).map(|i| f64::from(i) * hertz / f64::from(rate));
    turns.map(|turns| libm::sin(turns * TAU) as f32).collect()
}

/// How far a tone at another rate is from the same tone at 48 kHz, in decibels. The ends are left
/// out, because the silence around a recording is a part of its sound.
fn error(hertz: f64, rate: u32) -> f64 {
    let spec = WavSpec {
        channels: 1,
        sample_rate: rate,
        ..FLOAT
    };
    let recording = read_wav(&wav(spec, tone(hertz, rate))).expect("it can be played");
    assert_eq!(recording.len(), 48_000);
    let pairs = recording.iter().zip(tone(hertz, 48_000));
    let errors = pairs.map(|([left, _], right)| f64::from((left - right).abs()));
    let most = errors.skip(1000).take(46_000).fold(0.0, f64::max);
    20.0 * libm::log10(most)
}

#[test]
fn full_level_is_the_same_at_every_bit_depth() {
    for bits in [8, 16, 24, 32] {
        let spec = WavSpec {
            bits_per_sample: bits,
            sample_format: SampleFormat::Int,
            ..FLOAT
        };
        let half = 1_i32 << (bits - 2);
        let recording = read_wav(&wav(spec, [half, -half, -2 * (half - 1) - 2, 0])).unwrap();
        assert_eq!(*recording, [[0.5, -0.5], [-1.0, 0.0]], "{bits} bits");
    }
    let recording = read_wav(&wav(FLOAT, [0.5_f32, -0.5, 1.5, 0.0])).unwrap();
    assert_eq!(*recording, [[0.5, -0.5], [1.5, 0.0]]);
}

#[test]
fn a_single_channel_plays_on_both_sides() {
    let spec = WavSpec {
        channels: 1,
        ..FLOAT
    };
    let recording = read_wav(&wav(spec, [0.25_f32, -0.75])).unwrap();
    assert_eq!(*recording, [[0.25; 2], [-0.75; 2]]);
}

#[test]
fn another_sample_rate_sounds_the_same() {
    for rate in [22_050, 44_100, 88_200, 96_000, 192_000] {
        for hertz in [50.0, 1000.0, 10_000.0] {
            let error = error(hertz, rate);
            assert!(error < -90.0, "{hertz} Hz at {rate}: {error} dB");
        }
    }
    // The highest tone that people hear.
    assert!(error(20_000.0, 44_100) < -80.0);
}

/// Otherwise it would come back as a tone at 18 kHz.
#[test]
fn a_tone_that_is_too_high_for_the_engine_is_gone() {
    let spec = WavSpec {
        channels: 1,
        sample_rate: 96_000,
        ..FLOAT
    };
    let recording = read_wav(&wav(spec, tone(30_000.0, 96_000))).unwrap();
    let middle = recording[1000..47_000].iter().flatten();
    let peak = middle.fold(0.0, |peak, sample| sample.abs().max(peak));
    assert!(peak < 3e-5, "{peak}");
}

#[test]
fn a_file_that_cannot_be_played_says_why() {
    let message = |file: &[u8]| read_wav(file).unwrap_err().to_string();
    assert!(message(b"ID3 this is an MP3").contains("ffmpeg -i sound.mp3 sound.wav"));

    let surround = WavSpec {
        channels: 6,
        ..FLOAT
    };
    let surround = wav(surround, [0.0_f32; 6]);
    assert_eq!(
        message(&surround),
        "it has 6 channels, but must have 1 or 2"
    );

    let slow = WavSpec {
        sample_rate: 100,
        ..FLOAT
    };
    let slow = wav(slow, [0.0_f32; 2]);
    assert_eq!(
        message(&slow),
        "it has 100 Hz, but must have from 8000 to 384000"
    );

    let broken = wav(FLOAT, [0.0, f32::NAN]);
    assert_eq!(message(&broken), "some of its samples aren't numbers");
}
