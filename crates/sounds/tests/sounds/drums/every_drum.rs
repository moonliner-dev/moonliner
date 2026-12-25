//! What all drums have in common.

use std::slice;

use moonliner_engine::Frame;
use serde_json::{Value, json};

use super::{DRUMS, at, hit};
use crate::{
    measure::{
        assert_within, db, difference, peak, power, powers, real, samples, share, sharpness,
    },
    studio::{TICKS, jump, note, play, play_start, set},
};

#[test]
fn starts_on_time_and_never_gets_too_loud() {
    for (drum, pitch) in DRUMS {
        let audio = hit(drum, &json!({}), pitch);
        let peak_level = peak(&audio);
        // Together they make a kit, in which the metal is far quieter than the skins.
        let expected = match drum {
            "hat" | "shaker" => 0.12..0.35,
            "cymbal" | "cowbell" => 0.3..0.5,
            _ => 0.6..1.0,
        };
        assert_within(peak_level, expected);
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
fn has_room_for_the_loudest_parts() {
    let click = json!({ "clickLevel": 1 });
    let snare = json!({ "bodyLevel": 1, "snapLevel": 1 });
    let drums = [
        ("kick", 31.0, &click),
        ("rim", 60.0, &click),
        ("tom", 45.0, &click),
        ("snare", 60.0, &snare),
    ];
    for (drum, pitch, settings) in drums {
        for tick in 1..=12 {
            let audio = play_start(samples(100.0), drum, settings, &[at(tick, pitch)]);
            assert!(peak(&audio) < 1.1, "{} from {drum}", peak(&audio));
        }
    }
}

/// A drive makes the quiet parts of a sound louder, of which noise has more than a tone.
#[test]
fn stays_as_loud_when_its_noise_is_driven() {
    for drum in ["clap", "cymbal", "hat", "shaker", "snare"] {
        let level = |drive: f64| {
            let settings = json!({ "driveDb": drive, "variation": 0 });
            db(power(&play_start(samples(30.0), drum, &settings, &[at(0, 60.0)])).sqrt())
        };
        for (drive, margin) in [(6.0, 0.7), (12.0, 1.3), (24.0, 6.0)] {
            let louder = level(drive) - level(0.0);
            assert!(louder.abs() < margin, "{drum} by {louder} dB at {drive}");
        }
    }
}

/// Two sounds that have nothing in common hardly add up, and two that are the same get twice as
/// loud.
#[test]
fn has_noise_of_its_own() {
    let snare = json!({ "bodyLevel": 0, "snapHz": 1500, "variation": 0 });
    let clap = json!({ "hands": 1, "toneHz": 1500, "q": 0.6, "width": 0, "variation": 0 });
    let play = |drum, settings: &Value| play_start(samples(50.0), drum, settings, &[at(0, 60.0)]);
    let alike = |one: &[Frame], other: &[Frame]| {
        let both = one.iter().zip(other).map(|(a, b)| a[0] * b[0]).sum::<f64>();
        both / real(one.len()) / (power(one) * power(other)).sqrt()
    };
    let snared = play("snare", &snare);
    assert!(alike(&snared, &play("clap", &clap)).abs() < 0.2);
    assert_within(alike(&snared, &play("snare", &snare)), 0.99..1.01);
    let other = play("snare", &set(&snare, "seed", 1));
    assert!(alike(&snared, &other).abs() < 0.2);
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
        // A skin loses its highs. Wires, metal and hands keep almost all of them.
        let expected = match drum {
            "kick" | "tom" => -24.1..-22.0,
            "rim" | "cowbell" => -18.2..-16.0,
            _ => -14.6..-13.0,
        };
        assert_within(duller, expected);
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

/// The settings here let each drum ring without anything that is sharp by itself.
#[test]
fn follows_a_knob_while_it_rings_and_never_clicks() {
    for (drum, pitch, settings, knobs) in [
        (
            "kick",
            31.0,
            json!({ "dropSemitones": 0, "clickLevel": 0, "decaySeconds": 2, "driveDb": 12 }),
            [("driveDb", 0.0, 24.0), ("highCutHz", 60.0, 20_000.0)],
        ),
        (
            "rim",
            60.0,
            json!({ "tuneHz": 200, "shellHz": 100, "clickLevel": 0, "decaySeconds": 1 }),
            [("driveDb", 0.0, 12.0), ("shellLevel", 0.0, 1.0)],
        ),
        (
            "snare",
            60.0,
            json!({ "tuneHz": 100, "snapLevel": 0, "bodyDecaySeconds": 2 }),
            [("driveDb", 0.0, 12.0), ("bodyLevel", 0.2, 1.0)],
        ),
        (
            "tom",
            45.0,
            json!({ "dropSemitones": 0, "clickLevel": 0, "decaySeconds": 3 }),
            [("driveDb", 0.0, 12.0), ("overtones", 0.0, 1.0)],
        ),
    ] {
        for (knob, from, to) in knobs {
            let long = note(0, TICKS, pitch);
            let play = |value: Value| {
                let settings = set(&settings, knob, value);
                play_start(samples(1000.0), drum, &settings, slice::from_ref(&long))
            };
            let (low, high) = (play(json!(from)), play(json!(to)));
            let jumping = play(jump(from, 480, to));
            let (before, after) = (..samples(249.0), samples(350.0)..);
            assert!(difference(&jumping[before], &low[before]) < 1e-9);
            let wrong = difference(&jumping[after.clone()], &high[after.clone()]);
            assert!(wrong < 1e-3, "{knob} of {drum} is off by {wrong}");
            assert!(difference(&low[after.clone()], &high[after]) > 0.05);
            let click = sharpness(&jumping);
            // The dials take up to 2 ms to turn, and a click would have more than 0.1.
            assert!(click < 0.02, "{knob} of {drum} clicks with {click}");
        }
    }
}
