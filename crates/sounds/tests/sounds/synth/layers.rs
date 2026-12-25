//! Many voices, the sub and noise.

use moonliner_engine::Frame;
use serde_json::{Value, json};

use super::{note, play, render};
use crate::{
    measure::{assert_near, db, density, peak, power, spectrum, tone, whole_turns},
    studio::{QUARTER, with},
};

const START: usize = 1000;

/// A second of an A with three voices, half a semitone apart.
fn three_voices(settings: &Value) -> Vec<Frame> {
    let voices = json!({ "aUnison": 3, "aDetuneCents": 50 });
    let mut audio = render(&with(&voices, settings), &[note(0, 2016, 440.0)]);
    audio.drain(..START);
    audio.truncate(2 * QUARTER);
    audio
}

/// The pitches of the voices, from low to high.
fn pitches() -> [f64; 3] {
    [-50.0, 0.0, 50.0].map(|cents| 440.0 * libm::exp2(cents / 1200.0))
}

#[test]
fn spreads_the_pitches_of_its_voices_evenly() {
    let audio = three_voices(&json!({ "aWidth": 0 }));
    for hertz in pitches() {
        // The powers of the three add up to that of one.
        assert_near(tone(&audio, hertz)[0], 1.0 / 3.0_f64.sqrt(), 0.03);
    }
    for [left, right] in audio {
        assert_near(left, right, 1e-12);
    }
}

#[test]
fn spreads_its_voices_between_the_speakers() {
    let audio = three_voices(&json!({ "aWidth": 1 }));
    let [low, middle, high] = pitches().map(|hertz| tone(&audio, hertz));
    let one = 1.0 / 3.0_f64.sqrt();
    for (sides, expected) in [
        (low, [one * 2.0_f64.sqrt(), 0.0]),
        (middle, [one, one]),
        (high, [0.0, one * 2.0_f64.sqrt()]),
    ] {
        assert_near(sides[0], expected[0], 0.03);
        assert_near(sides[1], expected[1], 0.03);
    }
}

#[test]
fn is_as_loud_with_many_voices_as_with_one() {
    // Voices that are synced start again together all the time.
    let synced = json!({ "sync": "on", "aSemitones": 7 });
    for settings in [json!({}), synced] {
        let loudness = |voices: u32, hertz: f64| {
            let settings = with(&settings, &json!({ "aTable": "saw", "aUnison": voices }));
            db(power(&render(&settings, &[note(0, 1920, hertz)])).sqrt())
        };
        for hertz in [262.0, 392.0, 1047.0] {
            let one = loudness(1, hertz);
            for voices in [2, 16] {
                assert_near(loudness(voices, hertz), one, 1.0);
            }
        }
    }
}

#[test]
fn plays_a_sub_below_the_note() {
    let turns = 40;
    let play = |settings: Value| {
        let alone = json!({ "aLevel": 0, "subLevel": 0.5 });
        spectrum(&play(&with(&alone, &settings), whole_turns(turns)), START)
    };
    let usual = play(json!({}));
    assert_near(usual[turns / 2], 0.5, 1e-3);
    assert!(usual[turns] < 1e-5);
    let square = play(json!({ "subShape": "square", "subSemitones": -24 }));
    assert_near(square[3 * turns / 4] / square[turns / 4], 1.0 / 3.0, 1e-3);
}

#[test]
fn sends_the_sub_around_the_filters_if_it_is_told_to() {
    let level = |routing: &str| {
        let settings = json!({
            "aLevel": 0, "subLevel": 0.5, "subSemitones": 0, "subRouting": routing,
            "filter1Type": "highPass24", "filter1CutoffHz": 2000,
        });
        peak(&play(&settings, 50.0)[START..])
    };
    assert_near(level("direct"), 0.5, 1e-3);
    assert!(level("filters") < 1e-4);
}

/// The sub meets the kick, and has to do so in the same way each time.
#[test]
fn starts_every_sub_in_the_same_way() {
    let settings = json!({ "aLevel": 0, "subLevel": 1 });
    let audio = render(&settings, &[note(0, 480, 50.0), note(960, 480, 50.0)]);
    assert_eq!(audio[..QUARTER / 2], audio[QUARTER..][..QUARTER / 2]);
}

/// A second of noise.
fn noise(settings: &Value) -> Vec<Frame> {
    play(
        &with(&json!({ "aLevel": 0, "noiseLevel": 0.5 }), settings),
        440.0,
    )
}

#[test]
fn has_as_much_of_every_frequency_in_white_noise() {
    let expected = density(&noise(&json!({})), 100.0, 20_000.0);
    // A note that is driven is worked out in another way.
    let driven =
        json!({ "filter1Type": "highPass12", "filter1CutoffHz": 20, "filter1DriveDb": 0.001 });
    for settings in [json!({}), driven] {
        let audio = noise(&settings);
        for band in [
            [100.0, 1000.0],
            [1000.0, 4000.0],
            [4000.0, 10_000.0],
            [10_000.0, 18_000.0],
        ] {
            let level = density(&audio, band[0], band[1]);
            assert!(
                (0.8..1.25).contains(&(level / expected)),
                "{band:?} with {settings}"
            );
        }
    }
}

#[test]
fn plays_dark_and_bright_noise_equally_loudly() {
    let white = power(&noise(&json!({})));
    let tilt = |color: f64| {
        let audio = noise(&json!({ "noiseColor": color }));
        assert!((0.9..1.1).contains(&(power(&audio) / white)), "at {color}");
        density(&audio, 8000.0, 16_000.0) / density(&audio, 50.0, 500.0)
    };
    // Far from the middle at 1 kHz, a filter with one pole falls by the square of the ratio.
    assert!(tilt(-1.0) < 1.0 / 50.0);
    assert!(tilt(-0.5) < 0.5);
    assert!(tilt(0.5) > 2.0);
    assert!(tilt(1.0) > 10.0);
}

#[test]
fn plays_other_noise_on_each_side_and_with_each_note() {
    let settings = json!({ "aLevel": 0, "noiseLevel": 1 });
    let audio = render(&settings, &[note(0, 960, 440.0), note(960, 960, 440.0)]);
    let (first, second) = (&audio[START..QUARTER], &audio[QUARTER + START..2 * QUARTER]);
    // The power of a sum of two sounds that have nothing in common is the sum of their powers.
    let one = power(first);
    let sides = first.iter().map(|[left, right]| [left + right, 0.0]);
    assert_near(power(&sides.collect::<Vec<_>>()) / one, 1.0, 0.05);
    let notes = first
        .iter()
        .zip(second)
        .map(|(a, b)| [a[0] + b[0], a[1] + b[1]]);
    assert!((1.8..2.2).contains(&(power(&notes.collect::<Vec<_>>()) / one)));
    assert!(peak(first) <= 1.0);
}
