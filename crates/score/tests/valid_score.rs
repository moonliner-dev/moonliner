//! Which scores are accepted, and what is said about the rest.

use moonliner_score::{Meter, Score, ScoreError, ValidScore};
use serde_json::{Value, json};

const CHANGES: &str = include_str!("fixtures/changes.json");

fn changes() -> Score {
    serde_json::from_str(CHANGES).expect("the fixture has the shape of a score")
}

/// Changes one value in the fixture and returns the problems, one per line.
fn problems_after(pointer: &str, value: Value) -> Vec<String> {
    let mut json: Value = serde_json::from_str(CHANGES).expect("the fixture is JSON");
    *json
        .pointer_mut(pointer)
        .expect("the fixture has this value") = value;
    match ValidScore::from_json(&json.to_string()) {
        Ok(_) => vec![],
        Err(ScoreError::Invalid(problems)) => problems.iter().map(ToString::to_string).collect(),
        Err(error) => panic!("the score should be readable: {error}"),
    }
}

#[test]
fn accepts_a_score_with_nothing_wrong() {
    let score = ValidScore::from_json(CHANGES).unwrap();
    assert_eq!(*score, changes());
}

#[test]
fn explains_each_wrong_value() {
    let cases = [
        (
            "/tempo/0/bpm",
            json!(500),
            "tempo[0].bpm: is 500, but must be from 20 to 400",
        ),
        (
            "/tempo/0/at",
            json!(10),
            "tempo: must have a first entry that starts at 0",
        ),
        (
            "/tempo/1/at",
            json!(0),
            "tempo[1].at: must be later than the one before",
        ),
        (
            "/tempo/1/at",
            json!(17280),
            "tempo[1].at: must come before the end of the song",
        ),
        (
            "/meter/0/beats",
            json!(0),
            "meter[0].beats: is 0, but must be from 1 to 32",
        ),
        (
            "/meter/1/unit",
            json!(6),
            "meter[1].unit: must be 1, 2, 4, 8, 16 or 32",
        ),
        (
            "/meter/1/at",
            json!(1920),
            "meter[1].at: must be the start of a bar",
        ),
        (
            "/sections/1/name",
            json!(""),
            "sections[1].name: must not be empty",
        ),
        (
            "/sections/1/name",
            json!("intro"),
            "sections[1].name: is already used",
        ),
        (
            "/tracks/1/id",
            json!("piano"),
            "tracks[1].id: is already used",
        ),
        (
            "/tracks/0/id",
            json!("Lead Piano"),
            "tracks[0].id: must use only lowercase letters, digits and single hyphens",
        ),
        (
            "/tracks/0/gainDb",
            json!(30),
            "tracks[0].gainDb: is 30, but must be from -96 to 24",
        ),
        (
            "/tracks/0/pan",
            json!(-2),
            "tracks[0].pan: is -2, but must be from -1 to 1",
        ),
        (
            "/tracks/0/notes/2/length",
            json!(0),
            "tracks[0].notes[2].length: must be at least 1",
        ),
        (
            "/tracks/0/notes/2/length",
            json!(9601),
            "tracks[0].notes[2]: must finish by the end of the song",
        ),
        (
            "/tracks/0/notes/2/pitch",
            json!(128),
            "tracks[0].notes[2].pitch: is 128, but must be from 0 to 127",
        ),
        (
            "/tracks/0/notes/2/velocity",
            json!(1.5),
            "tracks[0].notes[2].velocity: is 1.5, but must be from 0 to 1",
        ),
        (
            "/tracks/0/notes/1/pitch",
            json!(57),
            "tracks[0].notes[1]: must start later than the note before, or start with it at a higher pitch",
        ),
    ];
    for (pointer, value, expected) in cases {
        assert_eq!(problems_after(pointer, value), [expected], "at {pointer}");
    }
}

#[test]
fn accepts_only_versioned_instrument_names() {
    for name in ["bass/round-low@1", "808/kick@12"] {
        assert!(problems_after("/tracks/0/instrument", json!(name)).is_empty());
    }
    for name in [
        "bass",
        "bass/round-low",
        "bass/round-low@",
        "bass/round-low@0",
        "bass/round-low@1.2",
        "bass/round--low@1",
        "Bass/round-low@1",
        "bass/low/round@1",
        "/round-low@1",
    ] {
        assert_eq!(
            problems_after("/tracks/0/instrument", json!(name)),
            ["tracks[0].instrument: must look like family/name@version, such as bass/round-low@1"],
            "for {name}"
        );
    }
}

#[test]
fn reports_every_problem_at_once() {
    let mut score = changes();
    score.version = 7;
    score.tracks[0].pan = f64::NAN;
    score.tracks[0].notes[0].velocity = 2.0;
    assert_eq!(score.problems().len(), 3);
}

#[test]
fn survives_the_largest_possible_values() {
    let problems = problems_after("/meter/0/beats", json!(u32::MAX));
    assert_eq!(
        problems,
        ["meter[0].beats: is 4294967295, but must be from 1 to 32"]
    );
    let problems = problems_after("/tracks/0/notes/2/length", json!(u32::MAX));
    assert_eq!(
        problems,
        ["tracks[0].notes[2]: must finish by the end of the song"]
    );
}

#[test]
fn names_the_place_of_a_value_with_the_wrong_type() {
    let json = CHANGES.replacen("\"pitch\": 57", "\"pitch\": \"A3\"", 1);
    let error = ValidScore::from_json(&json).unwrap_err().to_string();
    assert!(error.contains("tracks[0].notes[0].pitch"), "{error}");
}

#[test]
fn rejects_anything_after_the_score() {
    for extra in ["garbage", "}", CHANGES] {
        let error = ValidScore::from_json(&format!("{CHANGES}{extra}")).unwrap_err();
        assert!(error.to_string().contains("trailing characters"), "{error}");
    }
}

#[test]
fn recognises_another_version_even_if_its_fields_differ() {
    let error = ValidScore::from_json(r#"{ "version": 1, "effects": [] }"#).unwrap_err();
    assert_eq!(
        error.to_string(),
        "the score has version 1, but only version 0 can be read"
    );
}

#[test]
fn counts_bars_from_the_time_signature_before() {
    let mut score = changes();
    // One bar of 6/8 after the change to it, but not a whole number of them from 0.
    score.meter.push(Meter {
        at: 7680 + 2880,
        beats: 3,
        unit: 4,
    });
    assert_eq!(score.problems(), []);
}

#[test]
fn reports_a_missing_length_once() {
    assert_eq!(
        problems_after("/length", json!(0)),
        ["length: must be at least 1"]
    );
}

#[test]
fn shortens_a_long_list_of_problems() {
    let message_with = |problems: usize| {
        let mut score = changes();
        let note = score.tracks[0].notes[0].clone();
        score.tracks[0].notes = vec![note; problems + 1];
        ValidScore::try_from(score).unwrap_err().to_string()
    };
    let (full, shortened) = (message_with(20), message_with(1000));
    assert!(full.starts_with("the score has 20 problem(s):"));
    assert_eq!(full.lines().count(), 1 + 20);
    assert!(shortened.starts_with("the score has 1000 problem(s):"));
    assert_eq!(shortened.lines().count(), 1 + 20 + 1);
    assert!(shortened.ends_with("and 980 more"));
}
