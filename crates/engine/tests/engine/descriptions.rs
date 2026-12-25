//! What a library says about its instruments and effects.

use moonliner_engine::{Library, Settings};
use serde_json::{Value, json};

use crate::stand_ins::{self, Click, Volume};

fn description(all: impl serde::Serialize, name: &str) -> Value {
    let all = serde_json::to_value(all).expect("a description can be written as JSON");
    let all = all.as_array().expect("there is a list");
    let found = all.iter().find(|description| description["name"] == name);
    found.expect("the library has this").clone()
}

#[test]
fn describes_an_instrument() {
    assert_eq!(
        description(stand_ins::library().describe_instruments(), "test/click"),
        json!({
            "name": "test/click",
            "about": "Plays a single frame.",
            "settings": [{
                "name": "at",
                "about": "Which end of the note clicks.",
                "values": { "kind": "choice", "options": ["start", "end"] },
            }],
            "takesSidechain": false,
            "needsSidechain": false,
        })
    );
}

#[test]
fn describes_what_an_effect_takes() {
    let effects = stand_ins::library().describe_effects();
    let listener = description(&effects, "test/add-sidechain");
    assert_eq!(listener["takesSidechain"], true);
    assert_eq!(listener["needsSidechain"], true);
    let number = |effect, setting: usize| {
        description(&effects, effect)["settings"][setting]["values"].clone()
    };
    assert_eq!(
        number("test/volume", 1),
        json!({ "kind": "number", "usual": 1.0, "lowest": 0.1, "highest": 10.0, "moves": "byRatio" })
    );
    assert_eq!(number("test/volume", 0)["moves"], "evenly");
    assert_eq!(number("test/volume", 2)["moves"], "inTicks");
    assert_eq!(number("test/echo", 0)["moves"], "never");
}

#[test]
fn describes_a_recording() {
    let player = description(stand_ins::library().describe_instruments(), "test/player");
    assert_eq!(
        player["settings"][0]["values"],
        json!({ "kind": "recording" })
    );
}

/// Adds an effect that asks for the settings of `Volume` and for one more.
fn describe_with(ask: fn(&mut Settings<'_>)) {
    let mut library = Library::default();
    library.add_effect("test/wrong", "Is made wrong.", move |settings| {
        ask(settings);
        Volume::new(settings)
    });
    let _ = library.describe_effects();
}

#[test]
#[should_panic(expected = "times is asked for twice")]
fn refuses_two_settings_with_one_name() {
    describe_with(|settings| {
        settings.number("times", "The same again.", 1.0, 0.0..=1.0);
    });
}

#[test]
#[should_panic(expected = "depth is usually out of its range")]
fn refuses_a_usual_value_that_scores_may_not_use() {
    describe_with(|settings| {
        settings.number("depth", "How deep it goes.", 5.0, 0.0..=1.0);
    });
}

#[test]
#[should_panic(expected = "my_name/volume must look like owner/organ, made of")]
fn refuses_an_effect_that_no_score_could_name() {
    Library::default().add_effect("my_name/volume", "Multiplies the sound.", Volume::new);
}

#[test]
#[should_panic(expected = "my_name/click must look like owner/organ, made of")]
fn refuses_an_instrument_that_no_score_could_name() {
    Library::default().add_instrument("my_name/click", "Plays a single frame.", Click::new);
}
