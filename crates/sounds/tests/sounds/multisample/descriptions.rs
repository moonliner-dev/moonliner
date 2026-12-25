//! Reading a description, and what is wrong with it.

use std::collections::BTreeSet;

use moonliner_engine::Recordings;
use moonliner_sounds::{
    Multisample,
    multisample::{Loop, UsualEnvelope, Zone},
};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use super::{describe, level, library};
use crate::studio::set;

fn recordings() -> Recordings {
    Recordings::from([("a".to_owned(), level(1.0))])
}

/// Every problem of an instrument, as text.
fn problems(zones: &Value, fields: &Value) -> Vec<String> {
    match library(&describe(zones, fields), &recordings()) {
        Ok(_) => Vec::new(),
        Err(error) => error.problems.iter().map(ToString::to_string).collect(),
    }
}

#[test]
fn says_which_files_it_needs() {
    let zone = |file: &str| json!({ "file": file, "rootPitch": 60 });
    let instrument = describe(&json!([zone("b"), zone("a"), zone("b")]), &json!({}));
    assert_eq!(instrument.files(), BTreeSet::from(["a", "b"]));
}

#[test]
fn describes_the_settings_of_the_instrument() {
    let zones = json!([
        { "file": "a", "rootPitch": 60, "loKey": 40, "hiKey": 60 },
        { "file": "a", "rootPitch": 60, "loKey": 30, "hiKey": 50 },
    ]);
    let instrument = describe(&zones, &json!({ "envelope": { "releaseSeconds": 0.7 } }));
    let library = library(&instrument, &recordings()).expect("the description is right");
    let [description] = &library.describe_instruments()[..] else {
        panic!("there is one instrument");
    };
    assert_eq!(description.name, "test/many");
    assert_eq!(
        description.about,
        "Is a test. It has the pitches from 30 to 60."
    );
    let usual = |name: &str| {
        let settings = serde_json::to_value(&description.settings).expect("it can be written");
        let settings = settings.as_array().expect("there is a list").clone();
        let setting = settings.into_iter().find(|setting| setting["name"] == name);
        setting.expect("the setting exists")["values"]["usual"].clone()
    };
    assert_eq!(usual("releaseSeconds"), 0.7);
    assert_eq!(usual("sustain"), 1.0);
}

#[test]
fn comes_back_the_same_from_json() {
    let looped = json!({
        "file": "a", "rootPitch": 60.5, "trigger": "attack",
        "loop": { "startSeconds": 0.1, "endSeconds": 0.2 },
    });
    let instrument = describe(
        &json!([looped, { "file": "a", "rootPitch": 1 }]),
        &json!({}),
    );
    let json = serde_json::to_string(&instrument).expect("it can be written");
    let again: Multisample = serde_json::from_str(&json).expect("it can be read");
    assert_eq!(again, instrument);
}

/// What a list means would depend on the order of the fields in Rust.
#[test]
fn rejects_objects_that_are_written_as_lists() {
    fn error<T: DeserializeOwned>() -> String {
        let list = serde_json::from_value::<T>(json!([]));
        list.err().map_or(String::new(), |error| error.to_string())
    }
    let errors = [
        error::<Multisample>(),
        error::<UsualEnvelope>(),
        error::<Zone>(),
        error::<Loop>(),
    ];
    for error in &errors {
        assert!(error.contains("expected an object"), "{error}");
    }
    // The schema says how many there are.
    let schema = schemars::schema_for!(Multisample).to_value();
    let definitions = schema["$defs"].as_object().expect("there are some");
    let structs = definitions
        .values()
        .filter(|kind| kind["properties"].is_object());
    assert_eq!(errors.len(), structs.count() + 1);
}

/// They are the same as in a score.
#[test]
fn reads_numbers_like_a_score() {
    let read = |field: &str, value: Value| {
        let zone = json!({ "file": "a", "rootPitch": 60 });
        serde_json::from_value::<Zone>(set(&zone, field, value)).map_err(|error| error.to_string())
    };
    assert_eq!(read("loKey", json!(12.0)), read("loKey", json!(12)));
    assert_eq!(read("seqLength", json!(2.0)), read("seqLength", json!(2)));
    for (field, expected) in [
        ("rootPitch", "a MIDI note number such as 60"),
        ("gainDb", "a number"),
        ("hiKey", "a whole number"),
    ] {
        let error = read(field, json!("C4")).expect_err("it is a text");
        assert!(error.contains(&format!("expected {expected}")), "{error}");
    }
}

#[test]
fn takes_all_that_makes_sense() {
    let zones = json!([
        { "file": "a", "rootPitch": 127, "loKey": 127, "hiVelocity": 0.4 },
        {
            "file": "a", "rootPitch": 0, "loKey": 127, "loVelocity": 0.4, "seqLength": 2,
            "seqPosition": 2, "gainDb": -96,
            "loop": { "startSeconds": 0, "endSeconds": 1.001, "crossfadeSeconds": 10 },
        },
        { "file": "a", "rootPitch": 0, "loKey": 127, "loVelocity": 0.4, "seqLength": 2 },
        // The keys between these and the others are silent, and what is played at the end of a
        // note can be left out anywhere.
        { "file": "a", "rootPitch": 0, "hiKey": 0 },
        { "file": "a", "rootPitch": 0, "trigger": "release", "loVelocity": 0.6, "seqLength": 9 },
    ]);
    let fields = json!({ "velocityCrossfade": 0.4 });
    assert_eq!(problems(&zones, &fields), Vec::<String>::new());
}

#[test]
fn lists_everything_that_is_wrong() {
    assert_eq!(
        problems(&json!([]), &json!({})),
        ["zones: must have at least one zone"]
    );

    let fields = json!({
        "envelope": {
            "attackSeconds": -1, "holdSeconds": 21, "decaySeconds": 0, "releaseSeconds": 0,
            "sustain": 2, "curve": 2,
        },
        "velocityToLevel": 2,
        "velocityCrossfade": 0.5,
    });
    let zones = json!([
        { "file": "b", "rootPitch": 128, "loVelocity": -1, "hiVelocity": 2, "gainDb": 25 },
        { "file": "a", "rootPitch": 60, "loKey": 9, "hiKey": 8, "loVelocity": 0.6 },
        { "file": "a", "rootPitch": 60, "hiKey": 300, "loVelocity": 1, "hiVelocity": 0 },
        { "file": "a", "rootPitch": 60, "seqLength": 2, "seqPosition": 3 },
        { "file": "a", "rootPitch": 60, "seqPosition": 0 },
        {
            "file": "a", "rootPitch": 60, "trigger": "release",
            "loop": { "startSeconds": 0.5, "endSeconds": 0.5, "crossfadeSeconds": 11 },
        },
        { "file": "a", "rootPitch": 60, "loop": { "startSeconds": 1, "endSeconds": 2 } },
        { "file": "a", "rootPitch": 60, "loop": { "startSeconds": -1, "endSeconds": 1 } },
    ]);
    let loop_start = "must be before endSeconds, and before the end of the recording";
    let expected = [
        "envelope.attackSeconds: is -1, but must be from 0 to 20",
        "envelope.holdSeconds: is 21, but must be from 0 to 20",
        "envelope.decaySeconds: is 0, but must be from 0.001 to 20",
        "envelope.releaseSeconds: is 0, but must be from 0.002 to 20",
        "envelope.sustain: is 2, but must be from 0 to 1",
        "envelope.curve: is 2, but must be from -1 to 1",
        "velocityToLevel: is 2, but must be from 0 to 1",
        "zones[0].rootPitch: is 128, but must be from 0 to 127",
        "zones[0].loVelocity: is -1, but must be from 0 to 1",
        "zones[0].hiVelocity: is 2, but must be from 0 to 1",
        "zones[0].gainDb: is 25, but must be from -96 to 24",
        "zones[0].file: isn't loaded",
        "zones[1].hiKey: must be from loKey to 127",
        "zones[1].hiVelocity: must be further from loVelocity than velocityCrossfade",
        "zones[2].hiKey: must be from loKey to 127",
        "zones[2].hiVelocity: must be above loVelocity",
        "zones[2].hiVelocity: must be further from loVelocity than velocityCrossfade",
        "zones[3].seqPosition: must be from 1 to seqLength",
        "zones[4].seqPosition: must be from 1 to seqLength",
        "zones[5].loop: would never end, because nothing stops what is played when a note ends",
        &format!("zones[5].loop.startSeconds: {loop_start}"),
        "zones[5].loop.crossfadeSeconds: must be from 0 to 10",
        &format!("zones[6].loop.startSeconds: {loop_start}"),
        &format!("zones[7].loop.startSeconds: {loop_start}"),
    ];
    assert_eq!(problems(&zones, &fields), expected);
}

/// Otherwise somebody who listens has to find out why some notes are silent.
#[test]
fn finds_every_key_that_is_silent_at_times() {
    let zone = |keys: [u8; 2], velocities: [f64; 2], turn: [u32; 2]| {
        json!({
            "file": "a", "rootPitch": 60, "loKey": keys[0], "hiKey": keys[1],
            "loVelocity": velocities[0], "hiVelocity": velocities[1],
            "seqPosition": turn[0], "seqLength": turn[1],
        })
    };
    let zones = json!([
        zone([10, 20], [0.1, 1.0], [1, 1]),
        zone([30, 40], [0.0, 0.5], [1, 1]),
        zone([30, 34], [0.5, 1.0], [1, 1]),
        zone([35, 40], [0.6, 1.0], [1, 1]),
        zone([50, 60], [0.0, 1.0], [1, 3]),
        zone([50, 60], [0.0, 1.0], [3, 3]),
        zone([55, 60], [0.0, 0.7], [2, 3]),
        // Below a recording that is always there, turns can be left out.
        zone([70, 80], [0.0, 1.0], [1, 1]),
        zone([70, 80], [0.0, 1.0], [2, 4]),
    ]);
    let expected = [
        "zones: have nothing for key 10 at velocity 0",
        "zones: have nothing for key 35 at velocity 0.5",
        "zones: have nothing for key 50 at velocity 0 in turn 2 of 3",
        "zones: have nothing for key 55 at velocity 0.7 in turn 2 of 3",
    ];
    assert_eq!(problems(&zones, &json!({})), expected);
}

#[test]
fn needs_the_name_of_its_owner() {
    let zones = json!([{ "file": "a", "rootPitch": 60 }]);
    for name in ["piano", "owner/", "owner/grand piano", "a/b/c"] {
        assert_eq!(
            problems(&zones, &json!({ "name": name })),
            [
                "name: must look like owner/organ, made of letters and digits with single hyphens only between them"
            ]
        );
    }
}

#[test]
fn explains_what_is_wrong_in_one_message() {
    let instrument = describe(&json!([{ "file": "b", "rootPitch": 60 }]), &json!({}));
    let Err(error) = library(&instrument, &recordings()) else {
        panic!("a recording is missing");
    };
    let expected = "test/many can't be played:\n- zones[0].file: isn't loaded";
    assert_eq!(error.to_string(), expected);
}
