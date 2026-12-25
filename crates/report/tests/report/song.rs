//! The song as a whole.

use moonliner_report::Place;
use serde_json::{Value, json};

use crate::studio::{BAR, QUARTER, assert_near, held, report, track};

/// A tone that is quiet in the first bar, and 30 dB louder in the second.
fn step(quiet_db: f64) -> Value {
    json!({ "gainDb": { "keys": [
        { "at": 0, "value": quiet_db, "ease": "hold" }, { "at": BAR, "value": quiet_db + 30.0 }
    ] } })
}

#[test]
fn finds_the_loudest_place_and_the_last_sound() {
    let notes = [(0, QUARTER, 60), (4 * BAR, 2 * BAR, 60)];
    let report = report(&json!({
        "length": 8 * BAR, "tracks": [track("a", "synth", &notes, &json!({}))],
    }));
    let loudest = report.song.loudest.expect("the song is long enough");
    assert_eq!(loudest.at.bars, [5, 6]);
    assert_near(Some(report.song.seconds), 16.0, 0.0);
    // The note ends after 12 seconds, and then it fades.
    assert_near(report.song.silent_from_seconds, 12.2, 0.2);
}

#[test]
fn finds_where_the_mix_goes_over_full_level_and_what_the_master_does_about_it() {
    let limiter = json!({ "effects": [
        { "name": "limiter", "settings": { "gainDb": 3, "ceilingDb": -1 } }
    ], "gainDb": -2 });
    let song = |quiet_db| {
        let tracks = [held("a", 60, &step(quiet_db))];
        report(&json!({ "tracks": tracks, "master": limiter })).song
    };
    let peak = song(-60.0).peak_before_master.expect("there is a sound") + 60.0 - 30.0;
    // From here on, the second bar peaks at 5 dB. The limiter adds 3 dB and stops at -1 dB.
    let song = song(5.0 - peak - 30.0);
    assert_near(song.peak_before_master, 5.0, 0.1);
    assert_eq!(
        song.over_full_level,
        [Place {
            bars: [2, 2],
            seconds: [2.0, 4.0]
        }]
    );
    let pressed = song.pressed.expect("the limiter works");
    // It also looks between the samples, where this sound is up to 1 dB higher.
    assert_near(Some(pressed.by), 9.5, 0.5);
    assert_eq!(pressed.at.bars, [2, 2]);
    assert_near(song.true_peak, -3.0, 0.3);
}

#[test]
fn tells_what_a_limiter_does_from_what_an_equalizer_does() {
    // The equalizer takes 12 dB from this sound, and gives them back after the limiter.
    let shelf = |gain_db: i32| {
        json!({ "name": "equalizer", "settings": {
        "highShelfHz": 300, "highShelfGainDb": gain_db,
    } })
    };
    let pressed = |effects: Value| {
        let tracks = [held("a", 96, &json!({ "gainDb": 6 }))];
        report(&json!({ "tracks": tracks, "master": { "effects": effects } }))
            .song
            .pressed
    };
    let limiter = json!({ "name": "limiter", "settings": { "gainDb": 20 } });
    assert_eq!(pressed(json!([shelf(-12)])), None);
    let alone = pressed(json!([limiter])).expect("the limiter works").by;
    let between = pressed(json!([shelf(-12), limiter, shelf(12)]))
        .expect("the limiter works")
        .by;
    assert_near(Some(between), alone - 12.0, 0.5);
}

#[test]
fn hears_what_an_effect_of_the_master_listens_to() {
    // While the ghost plays, it turns everything down.
    let ghost = track(
        "ghost",
        "synth",
        &[(BAR, BAR, 60)],
        &json!({ "gainDb": -96, "output": "bus" }),
    );
    let settings = json!({ "thresholdDb": -24, "ratio": 100, "attackSeconds": 0 });
    let ducker = json!([{ "name": "compressor", "sidechain": "ghost", "settings": settings }]);
    let report = report(&json!({
        "tracks": [held("a", 60, &json!({ "gainDb": -20 })), ghost],
        "buses": [{ "id": "bus" }],
        "master": { "effects": ducker },
    }));
    let [before, after] = &report.bars[..] else {
        panic!("the song has two bars");
    };
    let pressed = report.song.pressed.expect("the compressor works");
    assert_eq!(pressed.at.bars, [2, 2]);
    assert_near(
        Some(pressed.by),
        before.loudness.unwrap() - after.loudness.unwrap(),
        1.0,
    );
}

#[test]
fn gives_the_same_answer_wherever_the_gain_comes_from() {
    let pressed = |fader: f64, limiter: f64| {
        let limiter = json!({ "name": "limiter", "settings": { "gainDb": limiter } });
        let tracks = [held("a", 60, &json!({ "gainDb": fader }))];
        let fields = json!({ "tracks": tracks, "master": { "effects": [limiter] } });
        report(&fields).song.pressed.expect("the limiter works").by
    };
    assert_near(Some(pressed(-4.0, 24.0)), pressed(20.0, 0.0), 0.1);
}

#[test]
fn has_little_to_say_about_silence() {
    let report = report(&json!({}));
    let song = &report.song;
    assert_eq!(
        (song.loudness, song.true_peak, song.mono_loss),
        (None, None, None)
    );
    assert_eq!((song.silent_from_seconds, song.pressed), (None, None));
    assert!(report.to_string().contains("Test: 2 bars, 4.0 s"));
}
