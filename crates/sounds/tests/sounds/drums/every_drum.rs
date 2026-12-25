//! What all drums have in common.

use std::slice;

use serde_json::{Value, json};

use super::{DRUMS, at, hit};
use crate::{
    measure::{assert_within, db, difference, peak, power, powers, samples, share, sharpness},
    studio::{TICKS, jump, note, play, play_start, set},
};

#[test]
fn starts_on_time_and_never_gets_too_loud() {
    for (drum, pitch) in DRUMS {
        let audio = hit(drum, &json!({}), pitch);
        let peak_level = peak(&audio);
        assert_within(peak_level, 0.6..1.0);
        // The attack of a drum is heard within a few milliseconds.
        let first = peak(&audio[..samples(2.0)]);
        assert!(first > 0.4 * peak_level, "{drum} starts at {first}");
    }
}

#[test]
fn plays_every_hit_about_as_loud() {
    for (drum, pitch) in DRUMS {
        let hits = (1..=12).map(|tick| play_start(1500, drum, &json!({}), &[at(tick, pitch)]));
        let hits: Vec<_> = hits.collect();
        let peaks = hits.iter().map(|audio| peak(audio));
        let loudest = peaks.fold(0.0, f64::max);
        assert!(loudest < 1.1, "{drum} gets as loud as {loudest}");
        let powers = || hits.iter().map(|audio| power(audio).sqrt());
        let range = db(powers().fold(0.0, f64::max) / powers().fold(1.0, f64::min));
        assert!(range < 4.0, "{drum} varies by {range} dB");
    }
}

/// The parts of a drum come on top of each other, however loud each of them is.
#[test]
fn has_room_for_the_loudest_click() {
    for tick in 1..=12 {
        let audio = play("kick", &json!({ "clickLevel": 1 }), &[at(tick, 31.0)]);
        assert!(peak(&audio) < 1.1, "{}", peak(&audio));
    }
}

/// The engine works on blocks of audio, and a note can start anywhere in one.
#[test]
fn sounds_the_same_whenever_it_starts() {
    for (drum, pitch) in DRUMS {
        let settings = json!({ "variation": 0 });
        let first = play_start(1500, drum, &settings, &[at(0, pitch)]);
        // At this tempo, a tick has 25 samples.
        for tick in [1, 2] {
            let silence = 25 * tick as usize;
            let later = play_start(silence + 1500, drum, &settings, &[at(tick, pitch)]);
            assert_eq!(peak(&later[..silence]), 0.0);
            assert_eq!(later[silence..], first, "{drum} at {tick}");
        }
    }
}

#[test]
fn ends_without_a_click_or_an_offset() {
    for (drum, pitch) in DRUMS {
        let audio = hit(drum, &json!({}), pitch);
        let end = &audio[audio.len() - samples(5.0)..];
        assert!(sharpness(end) < 1e-3, "{drum} clicks at the end");
        // Nobody hears what is below 15 Hz, but it takes away room for the rest.
        let rumble = share(&audio, 0.0..15.0);
        assert!(rumble < 0.02, "{drum} has {rumble} of its power there");
    }
}

/// A sound that goes on in silence takes time to render, and leaves a gap at the end of a song.
#[test]
fn is_over_when_it_has_faded() {
    for (drum, pitch) in DRUMS {
        let audio = hit(drum, &json!({}), pitch);
        let quiet = peak(&audio) / 2000.0;
        let last = audio.iter().rposition(|frame| peak(&[*frame]) > quiet);
        let last = last.expect("the drum is heard");
        assert!(last > audio.len() * 7 / 10, "{drum} is silent after {last}");
    }
}

#[test]
fn sounds_softer_and_duller_when_it_is_hit_softly() {
    for (drum, pitch) in DRUMS {
        let settings = json!({ "variation": 0 });
        let play_at = |velocity: f64| {
            let mut note = at(0, pitch);
            note["velocity"] = json!(velocity);
            play(drum, &settings, &[note])
        };
        let (hard, soft) = (play_at(1.0), play_at(0.5));
        // The level is the square of the velocity, and the highs fall up to twice as far.
        let level = db(power(&soft).sqrt() / power(&hard).sqrt());
        assert_within(level, -24.1..-12.0);
        let highs = |audio: &[_]| {
            let above = powers(audio)
                .into_iter()
                .filter(|(hertz, _)| *hertz > 12_000.0);
            above.map(|(_, power)| power).sum::<f64>().sqrt()
        };
        let duller = db(highs(&soft) / highs(&hard));
        assert_within(duller, -24.1..-22.0);
        assert_eq!(peak(&play_at(0.0)), 0.0);
    }
}

#[test]
fn varies_as_much_as_it_is_told() {
    for (drum, pitch) in DRUMS {
        let two = |variation: f64| {
            let settings = set(&json!({}), "variation", variation);
            let hits = [0, 6 * TICKS].map(|tick| at(tick, pitch));
            let mut audio = play_start(samples(6000.0) + 1500, drum, &settings, &hits);
            let second = audio.split_off(samples(6000.0));
            audio.truncate(1500);
            (audio, second)
        };
        let (first, second) = two(0.0);
        assert_eq!(difference(&first, &second), 0.0, "{drum} differs");
        let (first, second) = two(1.0);
        assert!(
            difference(&first, &second) > 0.05,
            "{drum} is always the same"
        );
        let louder = db(power(&first).sqrt() / power(&second).sqrt());
        assert_within(louder, -4.0..4.0);
    }
}

/// The settings here let the drum ring without anything that is sharp by itself.
#[test]
fn follows_a_knob_while_it_rings_and_never_clicks() {
    let settings = json!({ "dropSemitones": 0, "clickLevel": 0, "decaySeconds": 2, "driveDb": 12 });
    for (knob, from, to) in [("driveDb", 0.0, 24.0), ("highCutHz", 60.0, 20_000.0)] {
        let long = note(0, TICKS, 31.0);
        let play =
            |value: Value| play("kick", &set(&settings, knob, value), slice::from_ref(&long));
        let (low, high) = (play(json!(from)), play(json!(to)));
        let jumping = play(jump(from, 480, to));
        let (before, after) = (..samples(249.0), samples(350.0)..samples(1000.0));
        assert!(difference(&jumping[before], &low[before]) < 1e-9);
        let wrong = difference(&jumping[after.clone()], &high[after.clone()]);
        assert!(wrong < 1e-3, "{knob} is off by {wrong}");
        assert!(difference(&low[after.clone()], &high[after]) > 0.05);
        let click = sharpness(&jumping);
        // The dials take up to 2 ms to turn, and a click would have more than 0.1.
        assert!(click < 0.02, "{knob} clicks with {click}");
    }
}
