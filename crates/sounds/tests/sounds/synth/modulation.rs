//! What moves the dials.

use moonliner_engine::Frame;
use serde_json::{Value, json};

use super::{note, play, render, render_at};
use crate::{
    measure::{assert_near, peak, power, spectrum, whole_turns},
    studio::{QUARTER, slide, with},
};

/// Lets LFO 1 move the level between 0 and 1, at 2 turns in a second.
fn lfo(settings: &Value) -> Value {
    let all = json!({ "level": 0.5, "lfo1ToLevel": 0.5, "lfo1RateHz": 2, "aStart": "same" });
    with(&all, settings)
}

/// Where a source is that moves the level from 0 to 1, from the loudest sample in the 2 ms
/// before a time in seconds. The note is at 1 kHz.
fn height(audio: &[Frame], seconds: f64) -> f64 {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "it is small"
    )]
    let end = libm::round(seconds * 48_000.0) as usize;
    2.0 * peak(&audio[end - 96..end]) - 1.0
}

/// The names of all settings that let a source move a dial.
fn routes() -> Vec<(String, String)> {
    let instruments = moonliner_sounds::library().describe_instruments();
    let synth = instruments
        .iter()
        .find(|instrument| instrument.name == "synth");
    let settings = synth.expect("the library has the synth").settings.iter();
    let routes = settings.filter_map(|setting| setting.name.split_once("To"));
    routes
        .map(|(source, dial)| (source.to_owned(), dial.to_owned()))
        .collect()
}

/// Every source that stays at 1 is the same as turning the knob itself.
#[test]
fn lets_every_source_move_every_dial() {
    let base = json!({
        "aStart": "same", "aPosition": 0.3, "aLevel": 0.4, "bLevel": 0.4, "bStart": "same",
        "bPosition": 0.3, "aUnison": 3, "bUnison": 3, "aDetuneCents": 10, "bDetuneCents": 10,
        "level": 0.5, "filter1Type": "vowel", "filter2Type": "lowPass12",
        "filterRouting": "parallel", "releaseSeconds": 0.002,
        // These are always at 1.
        "envelope1AttackSeconds": 0, "envelope1Sustain": 1,
        "envelope2AttackSeconds": 0, "envelope2Sustain": 1,
        "lfo1Shape": "square", "lfo1RateHz": 0.01, "lfo2Shape": "square", "lfo2RateHz": 0.01,
    });
    // An octave above middle C, where the key is at 1 as well.
    let notes = [note(0, 120, 523.251_130_601_197_3)];
    let routes = routes();
    assert!(routes.len() > 100);
    let unmoved = render(&base, &notes);
    for (source, dial) in routes {
        // Chance is never exactly 1, and the velocity has its own way to move the level.
        if source == "chance" || (source.as_str(), dial.as_str()) == ("velocity", "Level") {
            continue;
        }
        let (first, rest) = dial.split_at(1);
        let knob = first.to_lowercase() + rest;
        let (knob, amount, value) = if let Some(filter) = knob.strip_suffix("Semitones") {
            if filter.starts_with("filter") {
                (format!("{filter}CutoffHz"), 12.0, json!(2000))
            } else {
                (knob, 7.0, json!(7))
            }
        } else if knob.ends_with("Resonance") {
            (knob, 5.0, json!(5.0 + std::f64::consts::FRAC_1_SQRT_2))
        } else if knob.ends_with("Cents") {
            (knob, 30.0, json!(40))
        } else {
            let before = base[&knob].as_f64().unwrap_or(0.0);
            (knob, 0.3, json!(before + 0.3))
        };
        let turned = render(&with(&base, &json!({ knob: value })), &notes);
        let route = format!("{source}To{dial}");
        let moved = render(&with(&base, &json!({ &route: amount })), &notes);
        let difference = |other: &[Frame]| {
            let frames = moved.iter().zip(other);
            power(
                &frames
                    .map(|(a, b)| [a[0] - b[0], a[1] - b[1]])
                    .collect::<Vec<_>>(),
            )
        };
        assert!(
            difference(&turned) < 0.001 * difference(&unmoved),
            "{route}"
        );
    }
}

#[test]
fn plays_every_shape() {
    // The heights at each eighth of a turn, just before the next one begins.
    let half = std::f64::consts::FRAC_1_SQRT_2;
    let shapes = [
        ("sine", [half, 1.0, half, 0.0, -half, -1.0, -half, 0.0]),
        ("triangle", [0.5, 1.0, 0.5, 0.0, -0.5, -1.0, -0.5, 0.0]),
        ("sawUp", [-0.75, -0.5, -0.25, 0.0, 0.25, 0.5, 0.75, 1.0]),
        ("sawDown", [0.75, 0.5, 0.25, 0.0, -0.25, -0.5, -0.75, -1.0]),
        ("square", [1.0, 1.0, 1.0, 1.0, -1.0, -1.0, -1.0, -1.0]),
    ];
    for (shape, heights) in shapes {
        let audio = play(&lfo(&json!({ "lfo1Shape": shape })), 1000.0);
        for (eighth, expected) in (9_u32..).zip(heights) {
            let height = height(&audio, f64::from(eighth) / 16.0);
            // The wave moves a little in the time that its height is measured in.
            assert!(
                (height - expected).abs() < 0.04,
                "{height} not {expected} in {shape}"
            );
        }
    }
}

#[test]
fn takes_another_height_at_random_with_each_turn() {
    let play = |shape: &str| {
        let settings = lfo(&json!({ "lfo1Shape": shape, "lfo1RateHz": 20 }));
        play(&settings, 1000.0)
    };
    let (steps, smooth) = (play("randomSteps"), play("randomSmooth"));
    let turns = || (1..19_u32).map(|turn| f64::from(turn) / 20.0);
    let heights: Vec<_> = turns().map(|start| height(&steps, start + 0.025)).collect();
    for (start, height_now) in turns().zip(&heights) {
        assert_near(height(&steps, start + 0.045), *height_now, 0.01);
    }
    let average = heights.iter().sum::<f64>() / 18.0;
    assert!(average.abs() < 0.4, "{average}");
    assert!(heights.iter().any(|height| *height > 0.5));
    assert!(heights.iter().any(|height| *height < -0.5));

    for (start, pair) in turns().zip(heights.windows(2)) {
        assert_near(height(&smooth, start + 0.001), pair[0], 0.05);
        assert_near(
            height(&smooth, start + 0.026),
            f64::midpoint(pair[0], pair[1]),
            0.08,
        );
    }
}

#[test]
fn starts_wherever_it_is_told_to() {
    let audio = play(&lfo(&json!({ "lfo1Phase": 0.25 })), 1000.0);
    assert_near(height(&audio, 0.5), 1.0, 0.01);
    assert_near(height(&audio, 0.75), -1.0, 0.01);
}

#[test]
fn begins_late_and_little_by_little() {
    let settings = json!({
        "lfo1Shape": "square", "lfo1RateHz": 0.1, "lfo1DelaySeconds": 0.2, "lfo1FadeSeconds": 0.4
    });
    let audio = play(&lfo(&settings), 1000.0);
    for (seconds, expected) in [(0.19, 0.0), (0.4, 0.5), (0.61, 1.0), (0.9, 1.0)] {
        assert_near(height(&audio, seconds), expected, 0.01);
    }
}

#[test]
fn follows_the_tempo() {
    let tempo = json!({ "keys": [{ "at": 0, "value": 120 }, { "at": 3840, "value": 180 }] });
    let settings = lfo(&json!({ "lfo1Shape": "sawUp", "lfo1Timing": "tempo" }));
    let audio = render_at(&tempo, &settings, &[note(0, 3840, 1000.0)]);
    for beat in [1.0, 2.0, 3.0] {
        // The integral of one over the tempo, which is 120 + 15 * beats.
        let seconds = 4.0 * libm::log(1.0 + beat / 8.0);
        assert!(height(&audio, seconds) > 0.98, "at beat {beat}");
        assert!(height(&audio, seconds + 0.006) < -0.95, "after beat {beat}");
    }
}

/// The LFO is at the same place at any time in the song, whichever note plays then.
#[test]
fn runs_through_the_whole_song() {
    let settings = json!({ "lfo1Start": "song", "lfo1RateHz": slide(0.7, 1920, 9.0) });
    for shape in ["sine", "randomSmooth"] {
        let settings = lfo(&with(&settings, &json!({ "lfo1Shape": shape })));
        let long = render(&settings, &[note(0, 1920, 1000.0)]);
        // The start of this note isn't at the start of a block.
        let late = render(&settings, &[note(0, 1, 1000.0), note(961, 959, 1000.0)]);
        for seconds in [0.6, 0.72, 0.9] {
            assert_near(height(&late, seconds), height(&long, seconds), 0.01);
        }
    }
    let settings = lfo(&json!({}));
    let audio = render(&settings, &[note(0, 720, 1000.0), note(841, 960, 1000.0)]);
    let start = 841.0 / 1920.0;
    assert_near(height(&audio, start + 0.125), 1.0, 0.01);
}

#[test]
fn moves_the_level_with_a_free_envelope() {
    let settings = json!({
        "aLevel": 0, "envelope2ToALevel": 1, "envelope2AttackSeconds": 0.2,
        "envelope2HoldSeconds": 0.1,
        "envelope2DecaySeconds": 0.2, "envelope2Sustain": 0.4, "envelope2Curve": 0,
        "envelope2ReleaseSeconds": 0.2, "releaseSeconds": 1, "curve": 0,
    });
    let audio = render(&settings, &[note(0, 1920, 1000.0)]);
    let level = |seconds: f64| f64::midpoint(height(&audio, seconds), 1.0);
    for (seconds, expected) in [
        (0.1, 0.5),
        (0.2, 1.0),
        (0.3, 1.0),
        (0.4, 0.7),
        (0.9, 0.4),
        (1.1, 0.18),
    ] {
        assert_near(level(seconds), expected, 0.01);
    }
}

#[test]
fn gives_each_note_a_chance_of_its_own() {
    let settings = json!({ "aLevel": 0.5, "chanceToALevel": 0.5 });
    let notes: Vec<_> = (0..20).map(|i| note(96 * i, 96, 1000.0)).collect();
    let audio = render(&settings, &notes);
    let heights = (0..20_u32).map(|i| height(&audio, f64::from(i) * 0.05 + 0.045));
    let heights: Vec<_> = heights.collect();
    assert!(heights.iter().any(|height| *height > 0.5));
    assert!(heights.iter().any(|height| *height < -0.5));
}

/// Two tracks that play the same notes don't have to sound the same.
#[test]
fn gives_a_note_another_chance_with_another_seed() {
    let play = |seed: u32| {
        let settings =
            json!({ "seed": seed, "aLevel": 0.5, "chanceToALevel": 0.5, "aStart": "same" });
        play(&settings, 1000.0)
    };
    assert_eq!(play(1), play(1));
    let heights = [0, 1, 2].map(|seed| height(&play(seed), 0.5));
    assert!((heights[0] - heights[1]).abs() > 0.01, "{heights:?}");
    assert!((heights[1] - heights[2]).abs() > 0.01, "{heights:?}");
}

/// The filter then does the same to every harmonic, wherever the note is.
#[test]
fn follows_the_key_with_a_filter() {
    let settings = json!({
        "aPosition": 2.0 / 3.0, "filter1Type": "lowPass24", "filter1CutoffHz": 261.625_565,
        "keyToFilter1Semitones": 12,
    });
    let third = |bend: f64, turns: usize| {
        let mut note = note(0, 1920, whole_turns(turns) / libm::exp2(bend / 12.0));
        note["bend"] = json!(bend);
        let spectrum = spectrum(&render(&settings, &[note]), QUARTER);
        spectrum[3 * turns] / spectrum[turns]
    };
    let low = third(0.0, 19);
    assert_near(third(0.0, 95), low, 0.02 * low);
    // It also follows a note that is bent.
    assert_near(third(12.0, 95), low, 0.02 * low);
}

#[test]
fn never_leaves_the_range_of_a_dial() {
    let settings = json!({ "lfo1ToALevel": 1, "lfo1RateHz": 2, "lfo1ToPan": 1, "pan": -1 });
    let audio = play(&settings, 1000.0);
    assert!(peak(&audio) < 2.0_f64.sqrt() + 1e-9);
    assert!(peak(&audio[QUARTER - 200..QUARTER]) > 0.9);
}
