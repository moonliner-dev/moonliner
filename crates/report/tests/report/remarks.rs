//! A song without any mistakes, and what is said once there is one in it.

use moonliner_report::{Problem, Report};
use serde_json::{Value, json};

use crate::studio::{BAR, QUARTER, report, track};

/// Four bars of chords and hats that lead to four bars with everything.
fn song() -> Value {
    let beats = |from: u32, to: u32, every: u32, pitch: u8| -> Vec<_> {
        let times = (from * BAR..to * BAR).step_by(every as usize);
        times.map(|at| (at, every / 2, pitch)).collect()
    };
    let chords: Vec<_> = (0..8)
        .flat_map(|bar| [57, 60, 64].map(|pitch| (bar * BAR, BAR, pitch)))
        .collect();
    let melody: Vec<_> = (16..32)
        .map(|beat| (beat * QUARTER, QUARTER, [76, 74, 72, 79][beat as usize % 4]))
        .collect();
    let saw = |id: &str, notes: &[_], gain_db: i32| {
        let mut track = track(id, "synth", notes, &json!({ "gainDb": gain_db }));
        track["instrument"]["settings"] = json!({ "aTable": "saw", "aUnison": 3, "aWidth": 1 });
        track
    };
    json!({
        "length": 8 * BAR,
        "sections": [{ "at": 0, "name": "Build" }, { "at": 4 * BAR, "name": "First drop" }],
        "tracks": [
            saw("chords", &chords, -11),
            saw("lead-synth", &melody, -5),
            saw("bass", &beats(4, 8, QUARTER / 2, 33), -9),
            track("kick", "kick", &beats(4, 8, QUARTER, 31), &json!({ "gainDb": -10 })),
            track("hat", "hat", &beats(0, 8, QUARTER / 2, 60), &json!({ "gainDb": -6 })),
        ],
        "master": { "effects": [{ "name": "limiter", "settings": { "gainDb": 4 } }] },
    })
}

/// The report after some values of the song are changed. Each is found by its JSON pointer.
fn change(changes: &[(&str, Value)]) -> Report {
    let mut song = song();
    for (pointer, value) in changes {
        *song.pointer_mut(pointer).expect("the song has this value") = value.clone();
    }
    report(&song)
}

const CHORDS: &str = "/tracks/0/channel/gainDb";
const LEAD: &str = "/tracks/1/channel/gainDb";
const BASS: &str = "/tracks/2/channel/gainDb";
const KICK: &str = "/tracks/3/channel/gainDb";
const HAT: &str = "/tracks/4/channel/gainDb";
const MASTER: &str = "/master/effects";

#[track_caller]
fn assert_remarks(changes: &[(&str, Value)], expected: &[(Problem, Option<&str>, [u32; 2])]) {
    let report = change(changes);
    let found = report.remarks.iter();
    let found: Vec<_> = found
        .map(|remark| (remark.problem, remark.track.as_deref(), remark.at[0].bars))
        .collect();
    assert_eq!(found, expected, "{report}");
}

#[test]
fn says_nothing_about_a_song_without_mistakes() {
    assert_remarks(&[], &[]);
}

#[test]
fn finds_a_track_that_makes_no_sound() {
    let expected = [(Problem::Silent, Some("lead-synth"), [5, 8])];
    assert_remarks(&[(LEAD, json!(-96))], &expected);
}

#[test]
fn finds_a_main_part_that_drowns() {
    let expected = [(Problem::Drowned, Some("lead-synth"), [5, 8])];
    assert_remarks(&[(LEAD, json!(-23))], &expected);
}

#[test]
fn finds_a_track_that_could_be_left_out() {
    let expected = [(Problem::Inaudible, Some("hat"), [1, 8])];
    assert_remarks(&[(HAT, json!(-34))], &expected);
}

#[test]
fn finds_a_mix_that_goes_over_full_level() {
    let expected = [(Problem::OverFullLevel, None, [1, 8])];
    assert_remarks(&[("/master", json!({ "gainDb": 6 }))], &expected);
}

#[test]
fn finds_a_mix_that_is_pressed() {
    // Too loud before the master, and too loud within it.
    let limiter = json!([{ "name": "limiter", "settings": { "gainDb": 18 } }]);
    let quiet_start = json!({ "keys": [
        { "at": 0, "value": -40, "ease": "hold" }, { "at": BAR, "value": -11 }
    ] });
    for (pointer, value) in [(KICK, json!(8)), (MASTER, limiter)] {
        let report = change(&[
            (pointer, value),
            (CHORDS, quiet_start.clone()),
            (HAT, json!(-20)),
        ]);
        let mut problems = report.remarks.iter().map(|remark| remark.problem);
        assert!(
            problems.any(|problem| problem == Problem::Pressed),
            "{report}"
        );
    }
}

#[test]
fn finds_a_song_that_is_too_quiet_or_too_loud() {
    for (gain_db, ceiling_db) in [(0, -14), (20, -1)] {
        let settings = json!({ "gainDb": gain_db, "ceilingDb": ceiling_db });
        let report = change(&[(MASTER, json!([{ "name": "limiter", "settings": settings }]))]);
        let mut problems = report.remarks.iter().map(|remark| remark.problem);
        assert!(
            problems.any(|problem| problem == Problem::Loudness),
            "{report}"
        );
    }
}

#[test]
fn finds_a_song_that_vanishes_in_mono() {
    let wide = json!({ "name": "width", "settings": { "width": 2, "bassMonoHz": 20 } });
    let chorus = json!({ "name": "chorus", "settings": { "mix": 1 } });
    let report = change(&[(MASTER, json!([chorus, wide, wide, { "name": "limiter" }]))]);
    let mut problems = report.remarks.iter().map(|remark| remark.problem);
    assert!(
        problems.any(|problem| problem == Problem::LostInMono),
        "{report}"
    );
}

#[test]
fn finds_a_drop_that_does_not_lift() {
    let louder = json!({ "keys": [
        { "at": 0, "value": -4, "ease": "hold" }, { "at": 4 * BAR, "value": -13 }
    ] });
    let expected = [(Problem::NoLift, None, [5, 8])];
    let changes = [
        (CHORDS, louder),
        (KICK, json!(-20)),
        (BASS, json!(-24)),
        (LEAD, json!(-12)),
    ];
    assert_remarks(&changes, &expected);
}

#[test]
fn only_expects_a_lift_where_the_name_promises_one() {
    let quieter = json!({ "keys": [
        { "at": 0, "value": 0, "ease": "hold" }, { "at": 4 * BAR, "value": -14 }
    ] });
    let master = json!({ "gainDb": quieter, "effects": [{ "name": "limiter" }] });
    for (name, promises) in [
        ("chorus", true),
        ("Drop 2", true),
        ("pre-chorus", false),
        ("after the drop", false),
        ("outro (chorus melody)", false),
    ] {
        let name_of = "/sections/1/name";
        let changes = [
            (name_of, json!(name)),
            ("/master", master.clone()),
            (KICK, json!(-96)),
        ];
        let report = change(&[&changes[..], &[(BASS, json!(-96))]].concat());
        let mut problems = report.remarks.iter().map(|remark| remark.problem);
        assert_eq!(
            problems.any(|problem| problem == Problem::NoLift),
            promises,
            "{name}"
        );
    }
}

#[test]
fn finds_a_main_part_that_vanishes_in_mono() {
    let wide = json!({ "name": "width", "settings": { "width": 2, "bassMonoHz": 20 } });
    let chorus = json!({ "name": "chorus", "settings": { "mix": 1 } });
    let channel = json!({ "gainDb": -8, "effects": [chorus, wide, wide] });
    let report = change(&[("/tracks/1/channel", channel)]);
    let problems = report
        .remarks
        .iter()
        .map(|remark| (remark.problem, remark.track.as_deref()));
    let expected = (Problem::PartLostInMono, Some("lead-synth"));
    assert!(problems.collect::<Vec<_>>().contains(&expected), "{report}");
}

#[test]
fn leaves_parts_alone_that_are_meant_to_sit_behind() {
    for name in ["backing-vocals", "lead-octave", "voice-double"] {
        let report = change(&[(LEAD, json!(-23)), ("/tracks/1/id", json!(name))]);
        let mut problems = report.remarks.iter().map(|remark| remark.problem);
        assert!(
            !problems.any(|problem| problem == Problem::Drowned),
            "{name}: {report}"
        );
    }
}

#[test]
fn only_asks_for_the_loudest_of_two_main_parts_that_play_the_same() {
    let double = |notes: &Value| {
        let mut song = song();
        let mut hook = song["tracks"][1].clone();
        hook["id"] = json!("hook");
        hook["notes"] = notes.clone();
        hook["channel"]["gainDb"] = json!(-26);
        song["tracks"]
            .as_array_mut()
            .expect("it is a list")
            .push(hook);
        let remarks = report(&song).remarks;
        remarks
            .iter()
            .any(|remark| remark.problem == Problem::Drowned)
    };
    let melody = &song()["tracks"][1]["notes"];
    let chords = &song()["tracks"][0]["notes"];
    assert!(!double(melody));
    assert!(double(chords));
}

#[test]
fn gives_advice_that_fits_the_master() {
    let limiter = json!({ "name": "limiter" });
    let louder = json!({ "name": "equalizer", "settings": { "midGainDb": 12 } });
    for (master, expected) in [
        (json!({ "gainDb": 6 }), "Put a limiter"),
        (
            json!({ "effects": [limiter, louder] }),
            "Move the limiter behind",
        ),
        (
            json!({ "effects": [limiter], "gainDb": 9 }),
            "Set the gainDb of the master to 0",
        ),
        (
            json!({ "effects": [limiter], "gainDb": -9 }),
            "The gainDb of the master turns it down",
        ),
    ] {
        let report = change(&[("/master", master)]);
        let mut advice = report.remarks.iter().map(|remark| &remark.advice);
        assert!(
            advice.any(|advice| advice.starts_with(expected)),
            "{expected}: {report}"
        );
    }
}

#[test]
fn finds_a_silent_end() {
    let expected = [(Problem::SilentEnd, None, [9, 11])];
    assert_remarks(&[("/length", json!(11 * BAR))], &expected);
}
