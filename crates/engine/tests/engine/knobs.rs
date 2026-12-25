//! What an instrument can find out about a knob.

use std::sync::mpsc;

use moonliner_engine::{Control, Recordings, Settings};
use serde_json::{Value, json};

use crate::{
    stand_ins,
    studio::{assert_near, renderer_with, song},
};

/// The range that a knob says it has, in a song with this tempo.
#[track_caller]
fn assert_range(
    read: fn(&mut Settings<'_>) -> Control,
    knob: &Value,
    tempo: &Value,
    expected: [f64; 2],
) {
    let (answer, answers) = mpsc::channel();
    let mut library = stand_ins::library();
    library.add_instrument("test/ask", "Asks its knob.", move |settings| {
        let range = read(settings).range();
        answer.send(range).expect("the test is waiting");
        stand_ins::Wave
    });
    let instrument = json!({ "name": "test/ask", "settings": { "knob": knob } });
    let tracks = json!([{ "id": "a", "instrument": instrument, "notes": [] }]);
    let song = song(&json!({ "tempo": tempo, "tracks": tracks }));
    renderer_with(&library, &song, &Recordings::new()).expect("the score fits the library");
    let range = answers.recv().expect("the instrument was made");
    assert_near(*range.start(), expected[0]);
    assert_near(*range.end(), expected[1]);
}

#[test]
fn knows_the_range_of_a_knob() {
    let number = |settings: &mut Settings<'_>| settings.number("knob", "A.", 1.0, -9.0..=9.0);
    let ratio = |settings: &mut Settings<'_>| settings.ratio("knob", "A.", 1.0, 0.1..=9.0);
    let curve = json!({ "keys": [
        { "at": 0, "value": 2 }, { "at": 1920, "value": 4 }, { "at": 3360, "value": 1 },
    ] });
    assert_range(number, &json!(3), &json!(120), [3.0, 3.0]);
    assert_range(number, &curve, &json!(120), [1.0, 4.0]);
    assert_range(ratio, &curve, &json!(120), [1.0, 4.0]);
}

/// A length in ticks is the longest where the song is the slowest, even if the knob stays
/// where it is.
#[test]
fn knows_the_range_of_a_length_in_ticks() {
    let ticks = |settings: &mut Settings<'_>| settings.ticks("knob", "A.", 960.0, 1.0..=9600.0);
    let tempo = json!({ "keys": [
        { "at": 0, "value": 120 }, { "at": 960, "value": 60 }, { "at": 2880, "value": 240 },
    ] });
    assert_range(ticks, &json!(960), &tempo, [0.25, 1.0]);
}
