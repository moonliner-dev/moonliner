//! What is said about a score that doesn't fit the library.

use moonliner_engine::Recordings;
use serde_json::{Value, json};

use crate::studio::{click, renderer, song, tone};

fn problems(song: &Value) -> Vec<String> {
    problems_with(song, &Recordings::new())
}

fn problems_with(song: &Value, recordings: &Recordings) -> Vec<String> {
    let problems = renderer(song, recordings)
        .err()
        .expect("the score doesn't fit")
        .0;
    problems.iter().map(ToString::to_string).collect()
}

#[test]
fn lists_everything_that_does_not_fit() {
    let volume = |settings| json!({ "name": "test/volume", "settings": settings });
    let curve = |value| json!({ "keys": [{ "at": 0, "value": 1 }, { "at": 1, "value": value }] });
    let mut song = song(&json!({
        "recordings": [{ "id": "rain", "file": "rain.wav" }],
        "tracks": [
            tone("a", &json!({ "effects": [
                volume(json!({ "times": 11 })),
                volume(json!({ "times": curve(-1) })),
                volume(json!({ "times": "loud" })),
                volume(json!({ "moves": "up" })),
                volume(json!({ "moves": 2 })),
                volume(json!({ "tims": 2 })),
            ] })),
            click("b", &json!({ "effects": [
                { "name": "test/volume", "sidechain": "a" },
                { "name": "test/echo", "settings": { "seconds": curve(2) } },
                // Making an echo this long would take more memory than there is.
                { "name": "test/echo", "settings": { "seconds": 1e9 } },
                { "name": "test/look-ahead", "settings": { "size": 1 } },
                { "name": "reverb" },
                { "name": "test/add-sidechain" },
            ] })),
        ],
        "master": { "effects": [{ "name": "limiter" }] },
    }));
    song["tracks"][0]["instrument"] = json!({ "name": "test/organ" });

    let effects = "but must be one of the effects: test/add-sidechain, test/echo, \
                   test/look-ahead, test/volume";
    let (a, b) = (
        "tracks[0] (a).channel.effects",
        "tracks[1] (b).channel.effects",
    );
    let expected = [
        "recordings[0] (rain): isn't loaded".to_owned(),
        "tracks[0] (a).instrument.name: is \"test/organ\", but must be one of the instruments: \
         test/click, test/hat, test/player, test/wave"
            .to_owned(),
        format!("{a}[0].settings.times: is 11, but must be from 0 to 10"),
        format!("{a}[1].settings.times.keys[1].value: is -1, but must be from 0 to 10"),
        format!("{a}[2].settings.times: must be a number or a curve"),
        format!(
            "{a}[3].settings.moves: is \"up\", but must be one of the options: evenly, byRatio, withTempo"
        ),
        format!(
            "{a}[4].settings.moves: must be one of these: \"evenly\", \"byRatio\", \"withTempo\""
        ),
        format!(
            "{a}[5].settings.tims: is \"tims\", but must be one of the settings: \
             times, timesByRatio, timesInTicks, moves"
        ),
        format!("{b}[0].sidechain: has no use here, because this effect only hears its own sound"),
        format!("{b}[1].settings.seconds: can't change during a song"),
        format!("{b}[2].settings.seconds: is 1000000000, but must be from 0.01 to 100"),
        format!("{b}[3].settings.size: is \"size\", but there are no settings"),
        format!("{b}[4].name: is \"reverb\", {effects}"),
        format!(
            "{b}[5].sidechain: must be the id of a track or bus, because this effect does nothing \
             without one"
        ),
        format!("master.effects[0].name: is \"limiter\", {effects}"),
    ];
    assert_eq!(problems(&song), expected);
}

#[test]
fn explains_a_wrong_recording() {
    let loaded = Recordings::from([
        ("rain".to_owned(), [].into()),
        ("hail".to_owned(), [].into()),
    ]);
    let problems_of = |settings: Value, recordings| {
        let mut song = song(&json!({
            "recordings": [{ "id": "rain", "file": "rain.wav" }],
            "tracks": [tone("a", &json!({}))],
        }));
        song["tracks"][0]["instrument"] = json!({ "name": "test/player", "settings": settings });
        problems_with(&song, recordings)
    };
    let place = "tracks[0] (a).instrument.settings.recording";
    for settings in [json!({}), json!({ "recording": 3 })] {
        assert_eq!(
            problems_of(settings, &loaded),
            [format!("{place}: must be the id of a recording")]
        );
    }
    assert_eq!(
        problems_of(json!({ "recording": "hail" }), &loaded),
        [format!(
            "{place}: is \"hail\", but must be one of the recordings: rain"
        )]
    );
    // The mistake is not in the setting if the file is missing.
    assert_eq!(
        problems_of(json!({ "recording": "rain" }), &Recordings::new()),
        ["recordings[0] (rain): isn't loaded"]
    );
}
