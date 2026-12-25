//! Where ticks fall in seconds and in bars.

use moonliner_score::{Knob, Position, Score, Timeline, ValidScore};
use serde_json::json;

fn song() -> Score {
    serde_json::from_str(include_str!("fixtures/song.json"))
        .expect("the fixture has the shape of a score")
}

fn timeline(score: Score) -> Timeline {
    Timeline::new(&ValidScore::try_from(score).expect("the score is valid"))
}

fn assert_close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < 1e-9,
        "expected {expected}, got {actual}"
    );
}

#[test]
fn follows_a_tempo_change() {
    let timeline = timeline(song());
    assert_close(timeline.seconds(0), 0.0);
    assert_close(timeline.seconds(960), 0.5);
    assert_close(timeline.seconds(7680), 4.0);
    assert_close(timeline.seconds(7680 + 960), 4.0 + 60.0 / 90.0);
}

/// The tempo is a straight line, so the time is the integral of one over that line. This
/// adds up very small steps instead, which is simple but slow.
#[test]
fn follows_a_tempo_that_changes_smoothly() {
    let mut score = song();
    score.tempo = serde_json::from_value(json!({
        "keys": [{ "at": 960, "value": 60 }, { "at": 9600, "value": 180 }]
    }))
    .unwrap();
    let bpm = |tick: f64| 60.0 + 120.0 * ((tick - 960.0) / 8640.0).clamp(0.0, 1.0);

    let timeline = timeline(score);
    let mut seconds = 0.0;
    for tick in 0..17280_u32 {
        assert!((timeline.seconds(tick) - seconds).abs() < 1e-6, "{tick}");
        seconds += 60.0 / (960.0 * bpm(f64::from(tick) + 0.5));
    }
}

/// The time between two corners has to pass evenly.
#[test]
fn finds_where_the_tempo_changes() {
    let mut score = song();
    score.tempo = serde_json::from_value(json!({ "keys": [
        { "at": 1000, "value": 60, "ease": "hold" },
        { "at": 2000, "value": 120 },
        { "at": 2600, "value": 90 },
    ] }))
    .unwrap();
    let timeline = timeline(score);
    let changes = |from, to| timeline.tempo_changes(from, to).collect::<Vec<_>>();
    assert_eq!(
        changes(0.0, 17280.0),
        [1000.0, 2000.0, 2240.0, 2480.0, 2600.0]
    );
    assert_eq!(changes(2000.0, 2480.0), [2240.0]);
    assert!(changes(3000.0, 9000.0).is_empty());
}

#[test]
fn counts_bars_across_a_meter_change() {
    let timeline = timeline(song());
    let position = |tick| timeline.position(tick);
    let at = |bar, beat, tick| Position { bar, beat, tick };
    assert_eq!(position(0), at(1, 1, 0));
    assert_eq!(position(3839), at(1, 4, 959));
    assert_eq!(position(3840), at(2, 1, 0));
    // From bar 3 the time signature is 6/8, so a beat is 480 ticks and a bar is 2880.
    assert_eq!(position(7680), at(3, 1, 0));
    assert_eq!(position(7680 + 2400), at(3, 6, 0));
    assert_eq!(position(7680 + 2880), at(4, 1, 0));
}

#[test]
fn does_not_drift_over_a_long_song() {
    let mut score = song();
    score.tempo = Knob::from(97.3);
    let beats = 5_000;
    score.length = beats * 960;
    let expected = f64::from(beats) * 60.0 / 97.3;
    let actual = timeline(score).seconds(beats * 960);
    // A hundredth of one sample at 48 kHz, after 51 minutes of music.
    assert!((actual - expected).abs() < 0.01 / 48_000.0);
}
