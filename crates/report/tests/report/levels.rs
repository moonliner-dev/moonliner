//! How loud each track is.

use serde_json::json;

use crate::studio::{BAR, QUARTER, assert_near, find, first, held, report, track};

#[test]
fn compares_each_track_with_the_mix() {
    let report = report(&json!({ "tracks": [
        held("loud", 60, &json!({})),
        held("quiet", 67, &json!({ "gainDb": -10 })),
    ] }));
    // The two have 10 and 1 of 11 parts of the power.
    assert_near(first(&report, "loud").level, -0.4, 0.3);
    assert_near(first(&report, "quiet").level, -10.4, 0.6);
}

#[test]
fn follows_a_track_through_its_buses() {
    // One track goes straight to the master, and the other loses and gets 12 dB on its way.
    let report = report(&json!({
        "tracks": [
            held("straight", 60, &json!({ "gainDb": -6 })),
            held("around", 67, &json!({ "gainDb": -12, "output": "first" })),
            held("beside", 72, &json!({ "gainDb": -30, "output": "first" })),
        ],
        "buses": [
            { "id": "first", "channel": { "gainDb": 12, "output": "second" } },
            { "id": "second", "channel": { "gainDb": -6 } },
        ],
    }));
    let straight = first(&report, "straight").level.expect("it can be heard");
    assert_near(first(&report, "around").level, straight, 0.6);
    // A bus is as loud as all that goes through it.
    assert_near(first(&report, "second").level, straight, 0.6);
    assert_near(first(&report, "first").level, straight, 0.6);
    assert_near(first(&report, "beside").level, straight - 18.0, 1.0);
}

#[test]
fn hears_what_the_effects_of_a_bus_take_away() {
    let filter = json!({ "name": "highPass", "settings": { "cutoffHz": 600 } });
    let report = report(&json!({
        "tracks": [
            held("bass", 36, &json!({ "output": "bus" })),
            held("bell", 84, &json!({ "gainDb": -10, "output": "bus" })),
        ],
        "buses": [{ "id": "bus", "channel": { "effects": [filter, filter, filter] } }],
    }));
    // The bass is at 65 Hz. Each filter takes 38 dB of it.
    assert_near(first(&report, "bell").level, 0.0, 0.1);
    assert!(
        first(&report, "bass")
            .level
            .is_none_or(|level| level < -60.0)
    );
}

#[test]
fn counts_the_copies_that_go_into_a_bus_with_other_sounds() {
    // The copy of the lead is 20 dB louder on the bus than the choir, and gets there at half time.
    let copy = json!({ "to": "bus", "gainDb": { "keys": [
        { "at": 0, "value": -96, "ease": "hold" }, { "at": BAR, "value": 0 }
    ] } });
    let report = report(&json!({
        "sections": [{ "at": 0, "name": "one" }, { "at": BAR, "name": "two" }],
        "tracks": [
            held("lead", 60, &json!({ "sends": [copy] })),
            held("choir", 60, &json!({ "gainDb": -20, "output": "bus" })),
        ],
        "buses": [{ "id": "bus" }],
    }));
    let choir = &find(&report, "choir").sections;
    assert_near(choir[0].level, -20.0, 1.0);
    assert_near(choir[1].level, -23.0, 2.0);
}

#[test]
fn tells_a_silent_track_from_one_that_does_not_play() {
    let from_bar_2 = [(BAR, BAR, 60)];
    let report = report(&json!({
        "length": 3 * BAR,
        "sections": [
            { "at": 0, "name": "one" }, { "at": BAR, "name": "two" }, { "at": 2 * BAR, "name": "three" }
        ],
        "tracks": [
            track("heard", "synth", &from_bar_2, &json!({})),
            track("muted", "synth", &from_bar_2, &json!({ "gainDb": -96 })),
            track("on-muted-bus", "synth", &from_bar_2, &json!({ "output": "bus" })),
            track("cut-off", "synth", &[(0, 3 * BAR, 72)], &json!({ "gainDb": { "keys": [
                { "at": 0, "value": 0, "ease": "hold" }, { "at": BAR, "value": -96 }
            ] } })),
        ],
        "buses": [{ "id": "bus", "channel": { "gainDb": -96 } }],
    }));
    let parts = |id: &str| {
        let sections = find(&report, id).sections.iter();
        sections
            .map(|part| (part.plays, part.level.is_some()))
            .collect::<Vec<_>>()
    };
    assert_eq!(parts("heard")[..2], [(false, false), (true, true)]);
    for id in ["muted", "on-muted-bus"] {
        assert_eq!(
            parts(id),
            [(false, false), (true, false), (false, false)],
            "{id}"
        );
        assert_eq!(find(&report, id).clearance, None, "{id}");
    }
    // Its only note starts before the track is muted.
    assert_eq!(
        parts("cut-off"),
        [(true, true), (false, false), (false, false)]
    );
}

#[test]
fn does_not_count_a_loud_sound_for_the_section_after_it() {
    let report = report(&json!({
        "sections": [{ "at": 0, "name": "one" }, { "at": BAR, "name": "two" }],
        "tracks": [
            track("loud", "synth", &[(0, BAR - 240, 60)], &json!({})),
            held("quiet", 72, &json!({ "gainDb": -50 })),
        ],
    }));
    assert_near(find(&report, "quiet").sections[1].level, 0.0, 0.1);
    assert_eq!(find(&report, "loud").sections[1].level, None);
}

#[test]
fn counts_a_note_that_comes_a_little_early_for_the_section_it_belongs_to() {
    let report = report(&json!({
        "sections": [{ "at": 0, "name": "one" }, { "at": BAR, "name": "two" }],
        "tracks": [track("a", "synth", &[(BAR - 20, QUARTER, 60)], &json!({}))],
    }));
    let plays: Vec<_> = find(&report, "a")
        .sections
        .iter()
        .map(|part| part.plays)
        .collect();
    assert_eq!(plays, [false, true]);
}

#[test]
fn measures_the_mids_that_do_not_come_from_drums() {
    let mids =
        |tracks: serde_json::Value| report(&json!({ "tracks": tracks })).sections[0].music_mids;
    let snare = track(
        "snare",
        "snare",
        &[(0, QUARTER, 60), (BAR, QUARTER, 60)],
        &json!({}),
    );
    assert_near(mids(json!([held("a", 84, &json!({}))])), 0.0, 0.2);
    assert_near(
        mids(json!([
            held("a", 84, &json!({})),
            held("b", 24, &json!({}))
        ])),
        0.0,
        1.0,
    );
    assert!(mids(json!([held("a", 24, &json!({}))])).is_none_or(|level| level < -30.0));
    assert!(mids(json!([held("a", 24, &json!({})), snare])).is_none_or(|level| level < -20.0));
}
