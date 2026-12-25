//! The bitcrusher.

use moonliner_engine::Recordings;
use serde_json::{Value, json};

use crate::{
    measure::amount,
    studio::{QUARTER, SONG, jump, play_through, render_song, sine},
};

/// The left speaker of a sine wave after a bitcrusher.
fn crush(hertz: f64, settings: &Value) -> Vec<f64> {
    let effect = json!([{ "name": "bitcrusher", "settings": settings }]);
    let audio = play_through(&effect, sine(hertz));
    audio.iter().map(|frame| frame[0]).collect()
}

/// How many different levels there are.
fn levels(audio: &[f64]) -> usize {
    let mut levels = audio.to_vec();
    levels.sort_by(f64::total_cmp);
    levels.dedup_by(|a, b| (*a - *b).abs() < 1e-9);
    levels.len()
}

#[test]
fn rounds_to_the_levels_of_its_bits() {
    // Rounding to the closest one also gives the one at the top.
    for (bits, expected) in [(1, 3), (2, 5), (4, 17)] {
        let audio = crush(101.0, &json!({ "bits": bits, "sampleRateHz": 48_000 }));
        assert_eq!(levels(&audio), expected, "{bits} bits");
        let half_a_step = 1.0 / libm::exp2(f64::from(bits));
        for (sample, [input, _]) in audio.iter().zip(sine(101.0)).take(1000) {
            assert!((sample - f64::from(input)).abs() <= half_a_step + 1e-9);
        }
    }
}

#[test]
fn takes_as_few_samples_as_its_rate() {
    for (rate, length) in [(48_000, 1), (12_000, 4), (8000, 6), (100, 480)] {
        let audio = crush(1.0, &json!({ "bits": 16, "sampleRateHz": rate }));
        let input = sine(1.0);
        for (i, sample) in audio.iter().enumerate().take(QUARTER) {
            let taken = f64::from(input[i / length * length][0]);
            assert!((sample - taken).abs() < 1e-4, "at {i} with {rate} Hz");
        }
    }
}

/// At 8000 samples in a second, 5000 Hz looks the same as 3000 Hz.
#[test]
fn makes_false_tones() {
    let settings = json!({ "bits": 16, "sampleRateHz": 8000 });
    let effect = json!([{ "name": "bitcrusher", "settings": settings }]);
    let audio = play_through(&effect, sine(5000.0));
    let false_tone = amount(&audio[..48_000], 3000.0)[0] / 24_000.0;
    assert!(false_tone > 0.5, "{false_tone}");
}

#[test]
fn moves_its_knobs() {
    let settings = json!({
        "bits": jump(2.0, 960, 16.0), "sampleRateHz": jump(48_000.0, 1920, 1000.0)
    });
    let audio = crush(101.0, &settings);
    assert_eq!(levels(&audio[..QUARTER]), 5);
    assert!(levels(&audio[QUARTER..2 * QUARTER]) > 200);
    // A thousand samples in a second, for half of it, and some of them are alike.
    assert!((100..=502).contains(&levels(&audio[2 * QUARTER..3 * QUARTER])));
}

#[test]
fn goes_from_the_input_to_the_crushed_sound() {
    let mixed = crush(101.0, &json!({ "bits": 1, "mix": 0.25 }));
    let wet = crush(101.0, &json!({ "bits": 1 }));
    for ((mixed, wet), [input, _]) in mixed.iter().zip(wet).zip(sine(101.0)).take(1000) {
        assert!((mixed - 0.75 * f64::from(input) - 0.25 * wet).abs() < 1e-9);
    }
}

/// A track that looks ahead makes the effects of the master start before the song.
#[test]
fn counts_from_the_start_of_the_song() {
    let play = |effects: &Value| {
        let note = json!({ "at": 0, "length": 3840, "pitch": 69, "velocity": 1 });
        let lead = json!({ "id": "a", "instrument": { "name": "synth" }, "notes": [note] });
        let other = json!({
            "id": "b", "instrument": { "name": "synth" }, "notes": [],
            "channel": { "effects": effects },
        });
        let crusher = json!({ "name": "bitcrusher", "settings": { "sampleRateHz": 7100 } });
        let song = json!({ "tracks": [lead, other], "master": { "effects": [crusher] } });
        render_song(&moonliner_sounds::library(), &song, &Recordings::new())
    };
    let late = json!([{ "name": "limiter" }]);
    assert_eq!(play(&json!([]))[..SONG], play(&late)[..SONG]);
}
