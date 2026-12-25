//! How a song goes from bar to bar.

use moonliner_report::Place;
use serde_json::json;

use crate::studio::{BAR, QUARTER, assert_near, held, report, track};

#[test]
fn describes_every_bar() {
    let report = report(&json!({
        "length": 3 * BAR,
        "tracks": [
            track("low", "synth", &[(0, BAR, 36), (BAR, 2 * BAR, 40)], &json!({})),
            track("high", "synth", &[(BAR, QUARTER, 72), (BAR, BAR, 76)], &json!({})),
            // The pitch of a drum isn't part of the tune.
            track("hat", "hat", &[(2 * BAR, 240, 90)], &json!({})),
        ],
    }));
    let bars = report.bars;
    let notes: Vec<_> = bars.iter().map(|bar| bar.notes).collect();
    let highest: Vec<_> = bars.iter().map(|bar| bar.highest_pitch).collect();
    assert_eq!(notes, [1, 3, 1]);
    assert_eq!(highest, [Some(36.0), Some(76.0), Some(40.0)]);
    assert_eq!((bars[0].tracks, bars[1].tracks), (1, 2));
    assert_eq!(
        bars[1].at,
        Place {
            bars: [2, 2],
            seconds: [2.0, 4.0]
        }
    );
}

#[test]
fn shows_a_song_that_gets_louder_and_a_bass_that_comes_in() {
    let step = json!({ "gainDb": { "keys": [
        { "at": 0, "value": -20, "ease": "hold" }, { "at": BAR, "value": -10 }
    ] } });
    let report = report(&json!({ "tracks": [
        track("chord", "synth", &[(0, BAR, 72), (BAR, BAR, 72)], &step),
        track("sub", "kick", &[(BAR, QUARTER, 31)], &json!({ "gainDb": -20 })),
    ] }));
    let [quiet, loud] = &report.bars[..] else {
        panic!("the song has two bars");
    };
    assert_near(loud.loudness, quiet.loudness.unwrap() + 10.0, 0.7);
    assert!(loud.low_end.unwrap() > quiet.low_end.unwrap() + 15.0);
}

#[test]
fn follows_the_tempo_and_the_meter() {
    let report = report(&json!({
        "length": BAR + 2 * 2880,
        "tempo": { "keys": [{ "at": 0, "value": 120, "ease": "hold" }, { "at": BAR, "value": 60 }] },
        "meter": [{ "at": 0, "beats": 4, "unit": 4 }, { "at": BAR, "beats": 6, "unit": 8 }],
        "sections": [{ "at": BAR, "name": "slow" }],
    }));
    let seconds: Vec<_> = report.bars.iter().map(|bar| bar.at.seconds).collect();
    assert_eq!(seconds, [[0.0, 2.0], [2.0, 5.0], [5.0, 8.0]]);
    let sections: Vec<_> = report
        .sections
        .iter()
        .map(|part| (&*part.name, part.at.bars))
        .collect();
    assert_eq!(sections, [("start", [1, 1]), ("slow", [2, 3])]);
}

#[test]
fn does_not_count_a_track_that_only_rings_on() {
    let mut bell = track("bell", "synth", &[(BAR - QUARTER, QUARTER, 72)], &json!({}));
    bell["instrument"]["settings"] = json!({ "releaseSeconds": 3 });
    let report = report(&json!({ "tracks": [held("pad", 60, &json!({})), bell] }));
    let tracks: Vec<_> = report.bars.iter().map(|bar| bar.tracks).collect();
    assert_eq!(tracks, [2, 1]);
}
