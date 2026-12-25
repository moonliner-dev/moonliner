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

/// Python writes them like this after a division, and JSON Schema calls them integers too.
#[test]
fn reads_whole_numbers_with_a_point() {
    let whole = "\"at\": 7680,\n          \"length\": 2880";
    assert!(SONG.contains(whole));
    let pointed = SONG.replace(whole, "\"at\": 7680.0, \"length\": 2.88e3");
    assert_eq!(read(&pointed), read(SONG));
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

/// Finds every object in a value that the format describes, by its place, and with its name in the
/// schema.
fn objects(
    schema: &Value,
    kind: &Value,
    value: &Value,
    path: &str,
    found: &mut Vec<(String, String)>,
) {
    if let Some(name) = kind["$ref"].as_str() {
        let kind = schema.pointer(&name[1..]).expect("it is defined");
        if value.is_object() && kind["properties"].is_object() {
            found.push((path.to_owned(), name.to_owned()));
        }
        objects(schema, kind, value, path, found);
    }
    for kind in kind["anyOf"].as_array().into_iter().flatten() {
        objects(schema, kind, value, path, found);
    }
    for (i, item) in value.as_array().into_iter().flatten().enumerate() {
        objects(schema, &kind["items"], item, &format!("{path}/{i}"), found);
    }
    for (name, value) in value.as_object().into_iter().flatten() {
        let field = kind["properties"].get(name);
        let field = field.unwrap_or(&kind["additionalProperties"]);
        objects(schema, field, value, &format!("{path}/{name}"), found);
    }
}

/// Changes each object of the fixture in turn, and returns what the reader says. Each kind of
/// object in the schema has to be there.
fn errors_after(change: impl Fn(&mut Value)) -> Vec<(String, String)> {
    let schema = schemars::schema_for!(Score).to_value();
    let song: Value = serde_json::from_str(SONG).expect("the fixture is JSON");
    let mut found = vec![(String::new(), "#".to_owned())];
    objects(&schema, &schema, &song, "", &mut found);

    let definitions = schema["$defs"].as_object().into_iter().flatten();
    let structs = definitions.filter(|(_, kind)| kind["properties"].is_object());
    for (name, _) in structs {
        let is_there = found
            .iter()
            .any(|(_, kind)| *kind == format!("#/$defs/{name}"));
        assert!(is_there, "the fixture has no {name}");
    }
    let errors = found.into_iter().map(|(path, _)| {
        let mut song = song.clone();
        change(song.pointer_mut(&path).expect("it was found there"));
        let error = serde_json::from_value::<Score>(song).expect_err("it has a mistake");
        (path, error.to_string())
    });
    errors.collect()
}

#[test]
fn rejects_fields_it_does_not_know() {
    for (path, error) in errors_after(|object| object["swing"] = json!(0.5)) {
        assert!(
            error.contains("unknown field `swing`"),
            "in {path}: {error}"
        );
    }
}

/// The schema allows no lists there, and what they mean would depend on the order of the fields.
#[test]
fn rejects_objects_that_are_written_as_lists() {
    let to_list = |object: &mut Value| {
        let values = object.as_object().unwrap().values();
        *object = values.cloned().collect();
    };
    for (path, error) in errors_after(to_list) {
        assert!(
            error.starts_with("invalid type: sequence, expected "),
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
