//! Where ticks fall in seconds and in bars.

use moonliner_score::{Knob, Position, Score, Timeline, ValidScore};
use serde_json::{Value, json};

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

fn timeline_at(tempo: Value) -> Timeline {
    let mut score = song();
    score.tempo = serde_json::from_value(tempo).expect("the tempo is a knob");
    timeline(score)
}

/// The tempo is a straight line, so the time is the integral of one over that line. This
/// adds up very small steps instead, which is simple but slow.
#[test]
fn follows_a_tempo_that_changes_smoothly() {
    let timeline = timeline_at(json!({
        "keys": [{ "at": 960, "value": 60 }, { "at": 9600, "value": 180 }]
    }));
    let bpm = |tick: f64| 60.0 + 120.0 * ((tick - 960.0) / 8640.0).clamp(0.0, 1.0);

    let mut seconds = 0.0;
    for tick in 0..17280_u32 {
        assert!((timeline.seconds(tick) - seconds).abs() < 1e-6, "{tick}");
        seconds += 60.0 / (960.0 * bpm(f64::from(tick) + 0.5));
    }
}

#[test]
fn finds_where_the_tempo_changes() {
    let timeline = timeline_at(json!({ "keys": [
        { "at": 1000, "value": 60, "ease": "hold" },
        { "at": 2000, "value": 40 },
        { "at": 2060, "value": 400 },
        { "at": 5000, "value": 90 },
    ] }));
    let changes = |from, to| timeline.tempo_changes(from, to).collect::<Vec<_>>();
    let all = changes(0.0, 17280.0);
    for key in [1000.0, 2000.0, 2060.0, 5000.0] {
        assert!(all.contains(&key), "{key}");
    }
    assert!(all.is_sorted());

    // Time has to pass evenly between two corners, even while the tempo rises tenfold in a
    // sixteenth of a beat.
    for corners in all.windows(2) {
        let [start, end] = [corners[0], corners[1]];
        let [from, middle, to] = [start, f64::midpoint(start, end), end];
        let half = timeline.seconds(middle) - timeline.seconds(from);
        let part = half / (timeline.seconds(to) - timeline.seconds(from));
        assert!((part - 0.5).abs() < 0.003, "{part} at {start}");
    }

    // Looking at a part of the song finds the same corners.
    let mut part = all.clone();
    part.retain(|&tick| tick > 2030.0 && tick < 4000.0);
    assert_eq!(changes(2030.0, 4000.0), part);
    assert!(changes(6000.0, 9000.0).is_empty());
}

#[test]
fn knows_how_long_a_tick_lasts() {
    let timeline = timeline_at(json!({ "keys": [
        { "at": 1000, "value": 60, "ease": "hold" },
        { "at": 2000, "value": 120 },
        { "at": 3000, "value": 240 },
    ] }));
    for (tick, before, after) in [
        (0.0, 60.0, 60.0),
        (2000.0, 60.0, 120.0),
        (2500.0, 180.0, 180.0),
        (9000.0, 240.0, 240.0),
    ] {
        let ticks_per_second = timeline.seconds_per_tick(tick).map(f64::recip);
        assert_close(ticks_per_second[0], before * 16.0);
        assert_close(ticks_per_second[1], after * 16.0);
    }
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
