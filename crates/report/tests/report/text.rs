//! The report as text and as JSON.

use serde_json::json;

use crate::studio::{BAR, QUARTER, held, report, track};

/// Continuous integration runs this on Linux, macOS and Windows, and on both Intel and ARM
/// processors, so it also shows that the numbers are the same everywhere. If a change to the text
/// or to a sound is intended, replace the file with what the test prints.
#[test]
fn writes_the_same_text_on_every_computer() {
    let beats: Vec<_> = (0..12).map(|beat| (beat * QUARTER, 240, 60)).collect();
    let hall = json!([{ "name": "reverb", "settings": { "mix": 1 } }]);
    let settings = json!({ "thresholdDb": -50, "ratio": 1.2 });
    let ducker = json!([{ "name": "compressor", "sidechain": "hat", "settings": settings }]);
    let report = report(&json!({
        "title": "A bit of everything",
        "length": 3 * BAR,
        "sections": [
            { "at": 0, "name": "intro" }, { "at": BAR, "name": "a rather long name" }
        ],
        "tracks": [
            held("chord", 60, &json!({
                "gainDb": 2, "effects": ducker, "sends": [{ "to": "hall", "gainDb": -9 }]
            })),
            track("lead", "synth", &[(BAR, BAR, 64)], &json!({ "gainDb": -18 })),
            track("hat", "hat", &beats, &json!({ "output": "drums" })),
            track("muted", "synth", &[(0, BAR, 72)], &json!({ "gainDb": -96 })),
        ],
        "buses": [
            { "id": "drums", "channel": { "gainDb": -6 } },
            { "id": "hall", "channel": { "effects": hall } },
        ],
        "master": { "effects": [{ "name": "limiter" }] },
    }));
    let text = report.to_string();
    assert_eq!(text, include_str!("../fixtures/report.txt"), "{text}");
}

#[test]
fn stays_short_if_the_song_is_long() {
    let report = report(&json!({
        "tempo": 400,
        "length": 135 * BAR,
        "tracks": [track("hat", "hat", &[(0, QUARTER, 60), (134 * BAR, QUARTER, 60)], &json!({}))],
    }));
    let text = report.to_string();
    let bars: Vec<_> = text
        .lines()
        .filter(|line| line.starts_with("BAR"))
        .collect();
    let first = "|    1     9    17    25    33    41    49    57    65    73    81    89    97   105   \
                 113   121";
    assert!(bars[0].ends_with(first), "{text}");
    assert_eq!(bars.len(), 2, "{text}");
}

#[test]
fn can_be_written_as_json() {
    let tracks = [
        held("quiet", 60, &json!({ "gainDb": -20 })),
        held("loud", 60, &json!({})),
    ];
    let json = serde_json::to_value(report(&json!({ "tracks": tracks }))).unwrap();
    assert_eq!(json["song"]["seconds"], 4.0);
    assert_eq!(
        json["sections"][0]["at"],
        json!({ "bars": [1, 2], "seconds": [0.0, 4.0] })
    );
    assert_eq!(json["tracks"][0]["clearance"]["hiddenBy"], "loud");
    assert_eq!(json["bars"][1]["highestPitch"], 60.0);
}
