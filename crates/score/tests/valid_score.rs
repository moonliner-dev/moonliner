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
            "tracks[0].id: must be lowercase letters and digits, with single hyphens only between them",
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
fn accepts_songs_of_up_to_an_hour() {
    let mut score = changes();
    score.tempo.truncate(1);
    score.meter.truncate(1);
    for bpm in 20..=400 {
        score.tempo[0].bpm = f64::from(bpm);
        score.length = bpm * 60 * 960;
        assert_eq!(score.problems(), [], "for an hour at {bpm}");
        score.length += 1;
        assert_eq!(score.problems().len(), 1, "for a tick more at {bpm}");
    }
}

#[test]
fn says_how_long_a_song_is_when_it_is_too_long() {
    // The first 7680 ticks last 4 seconds, and the rest are at 90.
    let hours = 7680 + 7196 * 90 * 960 / 60;
    assert_eq!(
        problems_after("/length", json!(hours)),
        ["length: makes the song last 7200 seconds at this tempo, but 3600 is the most"]
    );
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
fn accepts_hyphens_only_inside_a_track_id() {
    for id in ["a", "808", "low-bass-2"] {
        assert!(problems_after("/tracks/0/id", json!(id)).is_empty());
    }
    for id in ["", "-a", "a-", "a--b", "a_b"] {
        assert_eq!(problems_after("/tracks/0/id", json!(id)).len(), 1, "{id}");
    }
}

#[test]
fn explains_text_that_is_not_a_score() {
    let cases = [
        (
            CHANGES.replacen("\"pitch\": 57", "\"pitch\": \"A3\"", 1),
            "tracks[0].notes[0].pitch: invalid type: string \"A3\"",
        ),
        (
            CHANGES.replacen("\"length\": 1440", "\"length\": 0.5", 1),
            "tracks[0].notes[0].length: invalid type: floating point `0.5`, expected a whole number from 0 to 4294967295",
        ),
        (
            CHANGES.replacen("\"length\": 1440", "\"length\": 4294967296", 1),
            "tracks[0].notes[0].length: invalid value: integer `4294967296`, expected a whole number from 0 to 4294967295",
        ),
        (
            CHANGES.replacen("\"version\": 0", "\"version\": \"0\"", 1),
            "version: invalid type: string \"0\", expected a whole number from 0 to 4294967295",
        ),
        ("null".to_owned(), "invalid type: null, expected a score"),
        ("{}".to_owned(), "missing field `version`"),
        (
            CHANGES.trim_end_matches("\n}\n").to_owned(),
            "EOF while parsing",
        ),
        (format!("{CHANGES}{CHANGES}"), "trailing characters"),
    ];
    for (json, expected) in cases {
        let error = ValidScore::from_json(&json).unwrap_err().to_string();
        let expected = format!("the score can't be read: {expected}");
        assert!(error.starts_with(&expected), "{error}");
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
