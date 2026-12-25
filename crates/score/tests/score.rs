//! What a score looks like as JSON.

use moonliner_score::{Channel, Knob, Score};
use serde_json::{Value, json};

const SONG: &str = include_str!("fixtures/song.json");

fn read(json: &str) -> Score {
    serde_json::from_str(json).expect("the text has the shape of a score")
}

#[test]
fn reads_and_writes_the_same_score() {
    let mut score = read(SONG);
    // A fast but inexact parser reads this number back as 0.9856906946328696.
    score.tracks[0].notes[0].velocity = 0.985_690_694_632_869_5;
    let written = serde_json::to_string(&score).unwrap();
    assert_eq!(read(&written), score);
}

#[test]
fn fills_in_what_is_left_out() {
    let score = read(SONG);
    assert_eq!(score.tracks[0].notes[0].bend, Knob::Fixed(0.0));
    assert_eq!(score.audio_tracks[0].channel.gain_db, Knob::Fixed(0.0));

    let least = json!({
        "version": 1,
        "title": "Silence",
        "length": 1,
        "tempo": 120,
        "meter": [{ "at": 0, "beats": 4, "unit": 4 }],
        "tracks": [{ "id": "a", "instrument": { "name": "synth" }, "notes": [] }],
    });
    let score = read(&least.to_string());
    assert_eq!(score.tracks[0].channel, Channel::default());
    assert!(score.master.effects.is_empty());
}

/// Every object in the fixture gets a field that nothing knows.
#[test]
fn rejects_fields_it_does_not_know() {
    fn objects(value: &Value, path: &str, found: &mut Vec<String>) {
        match value {
            Value::Object(fields) => {
                // The names of settings belong to the instrument or the effect.
                if !path.ends_with("/settings") {
                    found.push(path.to_owned());
                }
                for (name, value) in fields {
                    objects(value, &format!("{path}/{name}"), found);
                }
            }
            Value::Array(items) => {
                for (i, item) in items.iter().enumerate() {
                    objects(item, &format!("{path}/{i}"), found);
                }
            }
            _ => {}
        }
    }

    let song: Value = serde_json::from_str(SONG).unwrap();
    let mut paths = Vec::new();
    objects(&song, "", &mut paths);
    assert!(paths.len() > 30);
    for path in paths {
        let mut song = song.clone();
        song.pointer_mut(&path).unwrap()["swing"] = json!(0.5);
        let error = serde_json::from_value::<Score>(song).unwrap_err();
        assert!(
            error.to_string().contains("unknown field `swing`"),
            "in {path}: {error}"
        );
    }
}

/// TypeScript shows the limits only in the descriptions, so those must be right.
#[test]
fn describes_every_limit() {
    let schema = schemars::schema_for!(Score).to_value();
    let definitions = schema["$defs"].as_object().unwrap().values();
    let mut limits = 0;
    for definition in definitions.chain([&schema]) {
        let Some(fields) = definition["properties"].as_object() else {
            continue;
        };
        for (name, field) in fields {
            let description = field["description"].as_str().unwrap();
            let numbers: Vec<f64> = description
                .split(|c: char| !c.is_ascii_digit() && c != '-')
                .filter_map(|number| number.parse().ok())
                .collect();
            let (min, max) = (field["minimum"].as_f64(), field["maximum"].as_f64());
            // Every tick is at least 0, which needs no mention.
            let min = min.filter(|&min| min != 0.0 || max.is_some());
            for limit in min.into_iter().chain(max) {
                assert!(numbers.contains(&limit), "{name}, {limit}: {description}");
                limits += 1;
            }
        }
    }
    // Twelve fields have two limits, and the length of a song, a note and a clip has one.
    assert_eq!(limits, 12 * 2 + 3);
}
