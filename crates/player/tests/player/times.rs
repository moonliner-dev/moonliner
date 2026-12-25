use moonliner_player::Times;
use moonliner_score::ValidScore;
use serde_json::json;

fn times(song: &serde_json::Value) -> Times {
    let score = ValidScore::from_json(&song.to_string()).expect("the score is valid");
    Times::new(&score)
}

#[test]
fn beats_follow_the_tempo_and_the_meter() {
    // A bar of 3/4 at 60 beats per minute, and then one of 6/8 at twice that.
    let times = times(&json!({
        "version": 1, "title": "Test", "length": 5760,
        "tempo": { "keys": [{ "at": 0, "value": 60, "ease": "hold" }, { "at": 2880, "value": 120 }] },
        "meter": [{ "at": 0, "beats": 3, "unit": 4 }, { "at": 2880, "beats": 6, "unit": 8 }],
        "sections": [{ "at": 0, "name": "a" }, { "at": 2880, "name": "b" }],
        "markers": [{ "at": 5760, "name": "end" }],
    }));
    let expected = json!({
        "seconds": 4.5,
        "bars": [0.0, 3.0],
        "beats": [0.0, 1.0, 2.0, 3.0, 3.25, 3.5, 3.75, 4.0, 4.25],
        "sections": [
            { "name": "a", "startSeconds": 0.0, "endSeconds": 3.0 },
            { "name": "b", "startSeconds": 3.0, "endSeconds": 4.5 },
        ],
        "markers": [{ "name": "end", "seconds": 4.5 }],
    });
    assert_eq!(serde_json::to_value(times).unwrap(), expected);
}
