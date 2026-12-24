//! What a score looks like as JSON.

use moonliner_score::Score;

const CHANGES: &str = include_str!("fixtures/changes.json");

fn read(json: &str) -> Score {
    serde_json::from_str(json).expect("the text has the shape of a score")
}

#[test]
fn reads_and_writes_the_same_score() {
    let mut score = read(CHANGES);
    // A fast but inexact parser reads this number back as 0.9856906946328696.
    score.tracks[0].notes[0].velocity = 0.985_690_694_632_869_5;
    let written = serde_json::to_string(&score).unwrap();
    assert_eq!(read(&written), score);
}

#[test]
fn rejects_fields_it_does_not_know() {
    // One field from each kind of object in a score.
    for known in ["title", "bpm", "beats", "name", "pan", "pitch"] {
        let known = format!("\"{known}\"");
        let json = CHANGES.replacen(&known, &format!("\"swing\": 0.5, {known}"), 1);
        let error = serde_json::from_str::<Score>(&json)
            .unwrap_err()
            .to_string();
        assert!(
            error.contains("unknown field `swing`"),
            "beside {known}: {error}"
        );
    }
}
