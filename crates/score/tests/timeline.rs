//! Where ticks fall in seconds and in bars.

use moonliner_score::{Position, Score, Timeline, ValidScore};

fn changes() -> Score {
    serde_json::from_str(include_str!("fixtures/changes.json"))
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
    let timeline = timeline(changes());
    assert_close(timeline.seconds(0), 0.0);
    assert_close(timeline.seconds(960), 0.5);
    assert_close(timeline.seconds(7680), 4.0);
    assert_close(timeline.seconds(7680 + 960), 4.0 + 60.0 / 90.0);
}

#[test]
fn counts_bars_across_a_meter_change() {
    let timeline = timeline(changes());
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
    let mut score = changes();
    score.tempo.truncate(1);
    score.tempo[0].bpm = 97.3;
    let beats = 5_000;
    score.length = beats * 960;
    let expected = f64::from(beats) * 60.0 / 97.3;
    let actual = timeline(score).seconds(beats * 960);
    // A hundredth of one sample at 48 kHz, after 51 minutes of music.
    assert!((actual - expected).abs() < 0.01 / 48_000.0);
}
