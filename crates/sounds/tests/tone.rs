//! The plain tone.

use moonliner_engine::{Frame, Recordings, Renderer};
use moonliner_score::ValidScore;
use serde_json::{Value, json};

/// Renders a note from 0.5 to 1 second, in a song of 2 seconds.
fn play(pitch: f64, bend: f64, velocity: f64, settings: &Value) -> Vec<Frame> {
    let note = json!({
        "at": 960, "length": 960, "pitch": pitch, "bend": bend, "velocity": velocity
    });
    let song = json!({
        "version": 1,
        "title": "Test",
        "length": 3840,
        "tempo": 120,
        "meter": [{ "at": 0, "beats": 4, "unit": 4 }],
        "tracks": [{
            "id": "a",
            "instrument": { "name": "tone", "settings": settings },
            "notes": [note],
        }],
    });
    let score = ValidScore::from_json(&song.to_string()).expect("the score is valid");
    let renderer = Renderer::new(&score, &moonliner_sounds::library(), &Recordings::new());
    renderer.expect("the tone exists").flatten().collect()
}

/// The loudest sample in the 5 ms before a time, which holds more than one wave.
fn level(audio: &[Frame], ms: usize) -> f64 {
    let samples = audio[(ms - 5) * 48..ms * 48].iter().flatten();
    samples.fold(0.0, |level, sample| sample.abs().max(level))
}

#[test]
fn plays_a_soft_note_softly() {
    for (velocity, expected) in [(1.0, 1.0), (0.5, 0.25), (0.0, 0.0)] {
        let level = level(&play(69.0, 0.0, velocity, &json!({})), 900);
        assert!((level - expected).abs() < 0.001, "{level} at {velocity}");
    }
}

#[test]
fn rises_and_fades_without_a_click() {
    // The note is let go in the middle of a wave, where a sudden stop would be easy to hear.
    let hertz = 475.0;
    let audio = play(
        69.0 + 12.0 * libm::log2(hertz / 440.0),
        0.0,
        1.0,
        &json!({}),
    );
    assert!(level(&audio, 510) > 0.99, "is at full level after 5 ms");
    assert!(level(&audio, 1000) > 0.99, "is held until the end");
    assert!((0.4..0.6).contains(&level(&audio, 1027)), "is half faded");
    assert!(level(&audio, 1056) < 1e-9, "is over");

    // A click is a jump that is larger than any step in the wave itself.
    let steepest = 2.0 * std::f64::consts::PI * hertz / 48_000.0;
    for pair in audio.windows(2) {
        assert!((pair[1][0] - pair[0][0]).abs() < steepest * 1.01);
    }
}

#[test]
fn can_swell_in_and_out() {
    // Each note takes the times that the knobs have when it starts and when it is let go.
    let slow = json!({
        "attackSeconds": { "keys": [{ "at": 0, "value": 5 }, { "at": 960, "value": 0.4 }] },
        "releaseSeconds": { "keys": [{ "at": 0, "value": 5 }, { "at": 1920, "value": 0.8 }] },
    });
    let audio = play(69.0, 0.0, 1.0, &slow);
    for (ms, expected) in [(700, 0.5), (950, 1.0), (1400, 0.5), (1799, 0.0)] {
        let level = level(&audio, ms);
        assert!((level - expected).abs() < 0.02, "{level} after {ms} ms");
    }
}

#[test]
fn leaves_out_what_no_speaker_can_play() {
    // This is about 25 kHz, which would be heard as 23 kHz.
    let audio = play(127.0, 12.0, 1.0, &json!({}));
    assert!(level(&audio, 900) < 1e-9);
}
