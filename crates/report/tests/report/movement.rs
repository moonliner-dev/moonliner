//! How far a track is pushed down and swings.

use serde_json::{Value, json};

use crate::studio::{BAR, QUARTER, assert_near, find, held, report, track};

/// A compressor that turns a sound down by about this many decibels while the ghost plays.
fn ducker(threshold_db: f64) -> Value {
    let settings = json!({
        "thresholdDb": threshold_db, "ratio": 100, "attackSeconds": 0, "releaseSeconds": 0.01,
    });
    json!([{ "name": "compressor", "sidechain": "ghost", "settings": settings }])
}

/// A track that only an effect hears. It plays in every second bar of eight.
fn ghost() -> Value {
    let notes = [1, 3, 5, 7].map(|bar| (bar * BAR, BAR, 60));
    track("ghost", "synth", &notes, &json!({ "gainDb": -96 }))
}

fn long(id: &str, channel: &Value) -> Value {
    track(id, "synth", &[(0, 8 * BAR, 72)], channel)
}

#[test]
fn measures_how_far_a_track_is_pushed_down_at_each_hit() {
    for threshold_db in [-20.0, -30.0] {
        let channel = json!({ "gainDb": -12, "effects": ducker(threshold_db) });
        let song = json!({ "length": 8 * BAR, "tracks": [long("piano", &channel), ghost()] });
        let report = report(&song);
        // The ghost plays in the second bar and not in the third.
        let loudness = |bar: usize| report.bars[bar].loudness.expect("the piano plays");
        let depth = find(&report, "piano").ducked;
        assert_near(depth, loudness(2) - loudness(1), 1.0);
        assert!(depth.is_some_and(|depth| depth > 5.0));
        assert_eq!(find(&report, "ghost").ducked, None);
    }
}

#[test]
fn adds_up_what_a_track_and_its_buses_do() {
    let ducked = |own: &Value, bus: &Value| {
        let channel = json!({ "gainDb": -12, "effects": own, "output": "band" });
        let report = report(&json!({
            "length": 8 * BAR,
            "tracks": [long("piano", &channel), ghost()],
            "buses": [{ "id": "band", "channel": { "effects": bus } }],
        }));
        assert_eq!(find(&report, "band").ducked.is_some(), *bus != json!([]));
        find(&report, "piano").ducked
    };
    let none = json!([]);
    let (one, other) = (ducker(-20.0), ducker(-24.0));
    let [own, bus] = [ducked(&one, &none), ducked(&none, &other)].map(Option::unwrap);
    assert_near(ducked(&one, &other), own + bus, 0.3);
}

#[test]
fn does_not_count_hits_while_a_track_rests() {
    // It plays in the first bar, and the first hit comes in the second.
    let channel = json!({ "effects": ducker(-20.0) });
    let short = track("piano", "synth", &[(0, QUARTER, 72)], &channel);
    let report = report(&json!({ "length": 8 * BAR, "tracks": [short, ghost()] }));
    assert_eq!(find(&report, "piano").ducked, None);
}

#[test]
fn finds_no_hits_where_the_other_sound_is_too_quiet() {
    // The song ends within a piece of 512 samples, while the piano still sounds.
    let channel = json!({ "effects": ducker(0.0) });
    let song = json!({ "length": 8 * BAR + 10, "tracks": [long("piano", &channel), ghost()] });
    assert_eq!(find(&report(&song), "piano").ducked, None);
}

#[test]
fn measures_how_far_a_balance_swings() {
    let keys = |pan: f64| -> Vec<_> {
        let sides = (0..8).map(|beat| (beat, if beat % 2 == 0 { -pan } else { pan }));
        sides
            .map(|(beat, pan)| json!({ "at": beat * QUARTER, "value": pan, "ease": "hold" }))
            .collect()
    };
    let report = report(&json!({ "tracks": [
        held("still", 60, &json!({ "pan": 0.6 })),
        held("moving", 64, &json!({ "pan": { "keys": keys(0.6) } })),
        held("jumping", 67, &json!({ "pan": { "keys": keys(1.0) } })),
    ] }));
    let sways = |id: &str| find(&report, id).sways;
    assert_eq!(sways("still"), Some(0.0));
    // The squares of the two gains are 1.6 and 0.4.
    assert_near(sways("moving"), 6.0, 0.2);
    assert!(sways("jumping").is_some_and(|db| db > 20.0));
}
