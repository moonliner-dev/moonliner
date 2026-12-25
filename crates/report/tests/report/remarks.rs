//! A song without any mistakes, and what is said once there is one in it.

use moonliner_report::{Problem, Report};
use serde_json::{Value, json};

use crate::studio::{BAR, QUARTER, held, report, track};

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

/// The song after some values are changed. Each is found by its JSON pointer.
fn change(changes: &[(&str, Value)]) -> Value {
    let mut song = song();
    for (pointer, value) in changes {
        *song.pointer_mut(pointer).expect("the song has this value") = value.clone();
    }
    song
}

/// The song with another track.
fn with(track: Value) -> Value {
    let mut song = song();
    song["tracks"]
        .as_array_mut()
        .expect("it is a list")
        .push(track);
    song
}

/// A volume that jumps from one value to another at a bar, counted from 0.
fn jump(from: f64, bar: u32, to: f64) -> Value {
    json!({ "keys": [{ "at": 0, "value": from, "ease": "hold" }, { "at": bar * BAR, "value": to }] })
}

/// Effects that make a sound vanish on a single speaker.
fn hollow() -> Value {
    let wide = json!({ "name": "width", "settings": { "width": 2, "bassMonoHz": 20 } });
    json!([{ "name": "chorus", "settings": { "mix": 1 } }, wide, wide])
}

const CHORDS: &str = "/tracks/0/channel/gainDb";
const LEAD: &str = "/tracks/1/channel/gainDb";
const HAT: &str = "/tracks/4/channel/gainDb";

const LIMITER: &str = "/master/effects/0/settings";

/// A kind of problem, the track that it is about, and the first place where it is.
type Expected<'a> = (Problem, Option<&'a str>, [u32; 2]);

#[track_caller]
fn assert_remarks(song: &Value, expected: &[Expected]) -> Report {
    let report = report(song);
    let found = report.remarks.iter();
    let found: Vec<_> = found
        .map(|remark| (remark.problem, remark.track.as_deref(), remark.at[0].bars))
        .collect();
    assert_eq!(found, expected, "{report}");
    report
}

/// Checks that there is only one remark, and the start of its advice.
#[track_caller]
fn assert_advice(song: &Value, problem: Problem, advice: &str) {
    let report = report(song);
    let [remark] = &report.remarks[..] else {
        panic!("{report}");
    };
    assert_eq!(remark.problem, problem, "{report}");
    assert!(remark.advice.starts_with(advice), "{report}");
}

#[test]
fn says_nothing_about_a_song_without_mistakes() {
    assert_remarks(&song(), &[]);
}

#[test]
fn finds_a_track_that_makes_no_sound() {
    let expected = [(Problem::Silent, Some("lead-synth"), [5, 8])];
    assert_remarks(&change(&[(LEAD, json!(-96))]), &expected);
}

#[test]
fn leaves_a_track_alone_that_is_only_there_to_be_listened_to() {
    let ducker = json!([{ "name": "compressor", "sidechain": "ghost" }]);
    let beats: Vec<_> = (0..32).map(|beat| (beat * QUARTER, 240, 31)).collect();
    let mut song = with(track("ghost", "kick", &beats, &json!({ "gainDb": -96 })));
    song["tracks"][0]["channel"]["effects"] = ducker;
    assert_remarks(&song, &[]);
}

#[test]
fn leaves_a_track_alone_that_is_muted_for_a_while() {
    let muted = jump(-11.0, 4, -96.0);
    assert_remarks(&change(&[(CHORDS, muted)]), &[]);

    let mut song = song();
    song["tracks"][0]["channel"]["output"] = json!("band");
    song["buses"] = json!([{ "id": "band", "channel": { "gainDb": jump(0.0, 4, -96.0) } }]);
    assert_remarks(&song, &[]);
}

#[test]
fn leaves_a_note_alone_that_has_faded_before_the_section_is_over() {
    let mut pluck = track(
        "pluck",
        "synth",
        &[(3 * BAR, 4 * BAR, 72)],
        &json!({ "gainDb": -6 }),
    );
    pluck["instrument"]["settings"] = json!({ "decaySeconds": 0.2, "sustain": 0 });
    assert_remarks(&with(pluck), &[]);
}

#[test]
fn finds_a_main_part_that_drowns() {
    let expected = [(Problem::Drowned, Some("lead-synth"), [5, 8])];
    assert_remarks(&change(&[(LEAD, json!(-23))]), &expected);
}

#[test]
fn does_not_hold_its_rests_against_a_main_part() {
    // One shout in four bars, about as loud as the lead.
    let shout = track(
        "hook",
        "synth",
        &[(6 * BAR, QUARTER / 2, 86)],
        &json!({ "gainDb": -6 }),
    );
    assert_remarks(&with(shout), &[]);
    let shout = track(
        "hook",
        "synth",
        &[(6 * BAR, QUARTER / 2, 86)],
        &json!({ "gainDb": -36 }),
    );
    assert_remarks(&with(shout), &[(Problem::Drowned, Some("hook"), [5, 8])]);
}

#[test]
fn asks_for_the_loudest_of_all_main_parts_that_play_the_same() {
    let double = |gain_db: i32, doubled_db: i32| {
        let mut song = change(&[(LEAD, json!(gain_db))]);
        let mut hook = song["tracks"][1].clone();
        hook["id"] = json!("hook");
        hook["channel"]["gainDb"] = json!(doubled_db);
        song["tracks"]
            .as_array_mut()
            .expect("it is a list")
            .push(hook);
        song
    };
    assert_remarks(&double(-5, -26), &[]);
    let both = [
        (Problem::Drowned, Some("lead-synth"), [5, 8]),
        (Problem::Drowned, Some("hook"), [5, 8]),
    ];
    assert_remarks(&double(-28, -28), &both);
}

#[test]
fn leaves_a_main_part_alone_that_is_heard_through_its_echo() {
    // The bus turns the copy up again. The copy is louder than the dry sound.
    let loud = json!([{ "name": "compressor", "settings": { "ratio": 1, "makeUpDb": 24 } }]);
    let mut song = change(&[(LEAD, json!(-24))]);
    song["buses"] = json!([{ "id": "crusher", "channel": { "effects": loud } }]);
    song["tracks"][1]["channel"]["sends"] = json!([{ "to": "crusher", "gainDb": -5 }]);
    assert_remarks(&song, &[]);
}

#[test]
fn does_not_look_for_main_parts_in_an_intro() {
    let filter =
        json!([{ "name": "lowPass", "settings": { "cutoffHz": jump(60.0, 4, 20_000.0) } }]);
    let notes: Vec<_> = (0..32)
        .map(|beat| (beat * QUARTER, QUARTER, 74 + (beat % 3) as u8))
        .collect();
    let mut song = with(track(
        "lead",
        "synth",
        &notes,
        &json!({ "gainDb": -3, "effects": filter }),
    ));
    song["tracks"][1]["id"] = json!("arp");
    let drowned = [(Problem::Drowned, Some("lead"), [1, 4])];
    assert_remarks(&song, &drowned);
    song["sections"][0]["name"] = json!("Intro");
    assert_remarks(&song, &[]);
}

#[test]
fn knows_main_parts_by_their_names() {
    // All of them are far below a loud chord.
    let main = [
        "vox",
        "singer",
        "leads",
        "lead",
        "lead-2",
        "vocal",
        "vocal-chorus",
        "theme",
    ];
    let support = [
        "lead-delay",
        "vocal-verb",
        "lead-riser",
        "vocal-fill",
        "voice-breath",
        "lead-atmos",
        "backing-vocals",
        "lead-octave",
        "voice-double",
        "melody-low",
    ];
    let mut tracks = vec![held("chord", 60, &json!({ "gainDb": -2 }))];
    for (id, start) in main.iter().chain(&support).zip(0..) {
        // No two play the same notes.
        let notes = [(start * 240, 240, 60)];
        tracks.push(track(id, "synth", &notes, &json!({ "gainDb": -20 })));
    }

    let song = json!({ "tracks": tracks });
    let expected: Vec<_> = main
        .iter()
        .map(|id| (Problem::Drowned, Some(*id), [1, 2]))
        .collect();
    assert_remarks(&song, &expected);
}

#[test]
fn finds_a_track_that_could_be_left_out() {
    let expected = [(Problem::Inaudible, Some("hat"), [1, 8])];
    assert_remarks(&change(&[(HAT, json!(-34))]), &expected);
}

#[test]
fn finds_a_main_part_that_vanishes_in_mono() {
    let channel = json!({ "gainDb": -8, "effects": hollow() });
    let expected = [
        (Problem::PartLostInMono, Some("lead-synth"), [5, 8]),
        // It is most of what plays.
        (Problem::LostInMono, None, [1, 8]),
    ];
    assert_remarks(&change(&[("/tracks/1/channel", channel)]), &expected);
}

#[test]
fn only_blames_a_bus_for_what_it_takes_away_itself() {
    let mut song = change(&[(
        "/tracks/0/channel",
        json!({ "gainDb": -24, "effects": hollow() }),
    )]);
    song["buses"] = json!([{ "id": "tones" }]);
    for track in [0, 1] {
        song["tracks"][track]["channel"]["output"] = json!("tones");
    }
    assert_remarks(&song, &[]);

    song["tracks"][0]["channel"]["effects"] = json!([]);
    song["buses"][0]["channel"] = json!({ "effects": hollow(), "gainDb": -6 });
    let expected = [
        (Problem::PartLostInMono, Some("lead-synth"), [5, 8]),
        (Problem::LostInMono, None, [1, 8]),
    ];
    assert_remarks(&song, &expected);
}

#[test]
fn finds_a_mix_that_goes_over_full_level() {
    let expected = [(Problem::OverFullLevel, None, [1, 8])];
    assert_remarks(&change(&[("/master", json!({ "gainDb": 6 }))]), &expected);
}

#[test]
fn finds_a_mix_that_is_pressed() {
    let expected = [
        (Problem::Pressed, None, [5, 5]),
        (Problem::Loudness, None, [1, 8]),
    ];
    assert_remarks(&change(&[(LIMITER, json!({ "gainDb": 18 }))]), &expected);
}

#[test]
fn finds_a_song_that_is_too_quiet_or_too_loud() {
    // Without the master, the song is about 5 dB too quiet.
    for (gain_db, expected) in [(0, true), (5, false), (10, true)] {
        let loudness = [(Problem::Loudness, None, [1, 8])];
        let expected = if expected { &loudness[..] } else { &[] };
        let settings = json!({ "gainDb": gain_db });
        assert_remarks(&change(&[(LIMITER, settings)]), expected);
    }
}

#[test]
fn finds_a_song_that_vanishes_in_mono() {
    let mut song = song();
    let mut effects = hollow().as_array().expect("it is a list").clone();
    effects.push(json!({ "name": "limiter", "settings": { "ceilingDb": -4 } }));
    song["master"]["effects"] = json!(effects);
    let report = assert_remarks(&song, &[(Problem::LostInMono, None, [1, 8])]);
    assert!(report.song.mono_loss.is_some_and(|loss| loss < 100.0));
}

#[test]
fn says_so_if_nothing_is_left_in_mono() {
    // The right side plays the same sound upside down.
    let side = |id: &str, pan: i32, phase: f64| {
        let channel = json!({ "gainDb": -5, "pan": pan, "output": "both" });
        let mut side = held(id, 72, &channel);
        side["instrument"]["settings"] =
            json!({ "aTable": "sine", "aStart": "same", "aPhase": phase });
        side
    };
    let tracks = [side("lead", -1, 0.0), side("mirror", 1, 0.5)];
    let song = json!({ "tracks": tracks, "buses": [{ "id": "both" }] });
    let expected = [
        (Problem::PartLostInMono, Some("lead"), [1, 2]),
        (Problem::LostInMono, None, [1, 2]),
    ];
    let report = assert_remarks(&song, &expected);
    assert_eq!(report.song.mono_loss, Some(100.0));
    assert_eq!(report.tracks[0].mono_loss, Some(100.0));
    assert!(
        report.remarks[0].text.contains("loses everything"),
        "{report}"
    );
}

/// The song with a chorus that is this much louder than what comes before it, and has as many
/// tracks.
fn chorus(louder_db: f64) -> Value {
    let mut song = song();
    let tracks = song["tracks"].as_array_mut().expect("it is a list");
    tracks.retain(|track| track["id"] == "chords" || track["id"] == "hat");
    song["sections"][1]["name"] = json!("chorus");
    song["master"] = json!({
        "effects": [{ "name": "limiter", "settings": { "gainDb": 9 } }],
        "gainDb": jump(0.0, 4, louder_db),
    });
    song
}

#[test]
fn finds_a_chorus_that_is_quieter_than_the_verse() {
    assert_remarks(&chorus(-1.2), &[]);
    assert_remarks(&chorus(-2.0), &[(Problem::NoLift, None, [5, 8])]);
}

#[test]
fn lets_a_chorus_be_a_little_quieter_if_it_is_fuller() {
    let fuller = |louder_db: f64| {
        let mut song = chorus(louder_db);
        let shaker = track(
            "rim",
            "rim",
            &[(4 * BAR, QUARTER, 60)],
            &json!({ "gainDb": -10 }),
        );
        song["tracks"]
            .as_array_mut()
            .expect("it is a list")
            .push(shaker);
        song
    };
    assert_remarks(&fuller(-2.4), &[]);
    assert_remarks(&fuller(-3.8), &[(Problem::NoLift, None, [5, 8])]);
}

#[test]
fn lets_a_chorus_be_quiet_that_has_half_as_many_tracks() {
    let mut song = chorus(-4.0);
    // The hats stop before the chorus, but the last one rings on into it.
    let hats: Vec<_> = (0..16).map(|beat| (beat * QUARTER, QUARTER, 60)).collect();
    song["tracks"][1] = track("hat", "hat", &hats, &json!({ "gainDb": -6 }));
    song["tracks"][1]["instrument"]["settings"] =
        json!({ "openDecaySeconds": 2, "openTicks": 960 });
    assert_remarks(&song, &[]);
}

#[test]
fn only_expects_a_lift_where_the_name_promises_one() {
    let mut song = chorus(-4.0);
    for name in ["chorus", "Drop 2", "THE REVEAL"] {
        song["sections"][1]["name"] = json!(name);
        assert_remarks(&song, &[(Problem::NoLift, None, [5, 8])]);
    }
    for name in [
        "pre-chorus",
        "after the drop",
        "outro (chorus melody)",
        "half-time chorus",
        "chorus a cappella",
        "anti-drop",
    ] {
        song["sections"][1]["name"] = json!(name);
        assert_remarks(&song, &[]);
    }
}

#[test]
fn finds_a_silent_end() {
    let expected = [(Problem::SilentEnd, None, [9, 11])];
    assert_remarks(&change(&[("/length", json!(11 * BAR))]), &expected);
}

#[test]
fn says_what_makes_the_mix_go_over_full_level() {
    let limiter = json!({ "name": "limiter", "settings": { "gainDb": 4 } });
    let louder =
        json!({ "name": "equalizer", "settings": { "midGainDb": 3, "lowShelfGainDb": 3 } });
    for (master, advice) in [
        (json!({ "effects": [louder] }), "Put a limiter"),
        (
            json!({ "effects": [limiter, louder] }),
            "Move the limiter behind",
        ),
        (
            json!({ "effects": [limiter], "gainDb": 2.5 }),
            "Set the gainDb of the master to 0, because it comes after all effects.",
        ),
    ] {
        let mut song = change(&[("/master", master)]);
        if advice.starts_with("Put") {
            song["tracks"][3]["channel"]["gainDb"] = json!(-1);
        }
        assert_advice(&song, Problem::OverFullLevel, advice);
    }
}

#[test]
fn says_what_makes_the_song_too_quiet_or_too_loud() {
    let limiter = |gain_db: f64, ceiling_db: f64| {
        let settings = json!({ "gainDb": gain_db, "ceilingDb": ceiling_db });
        json!([{ "name": "limiter", "settings": settings }])
    };
    for (master, advice) in [
        (
            json!({ "effects": limiter(4.0, -1.0), "gainDb": -9 }),
            "The gainDb of the master",
        ),
        // This is only a small part of what is missing.
        (
            json!({ "effects": limiter(0.0, -1.0), "gainDb": -1 }),
            "Turn up the gainDb of a limiter",
        ),
        (
            json!({ "effects": limiter(0.0, -12.0) }),
            "The ceilingDb of the limiter",
        ),
        (
            json!({ "effects": limiter(9.0, -1.0) }),
            "Platforms turn it down, so it only loses",
        ),
        (
            json!({ "effects": limiter(0.0, -10.0), "gainDb": 9 }),
            "Platforms turn it down, so nothing is won. Set the gainDb of the master",
        ),
    ] {
        assert_advice(&change(&[("/master", master)]), Problem::Loudness, advice);
    }
    // Without a limiter there is nothing to say about one.
    let loud = held("chord", 60, &json!({ "gainDb": 8 }));
    let song = json!({ "tracks": [loud] });
    assert_advice(
        &song,
        Problem::Loudness,
        "Platforms turn it down, so nothing is won. Turn down all",
    );
}

#[test]
fn only_talks_about_drums_if_there_are_any() {
    let limiter = json!({ "name": "limiter", "settings": { "gainDb": 18, "ceilingDb": -9 } });
    let mut song = change(&[("/master", json!({ "effects": [limiter] }))]);
    let text = |song: &Value, bar: u32| {
        let report = assert_remarks(song, &[(Problem::Pressed, None, [bar; 2])]);
        report.remarks[0].text.clone()
    };
    assert!(text(&song, 5).contains("flattens the drums"));
    let tracks = song["tracks"].as_array_mut().expect("it is a list");
    tracks.retain(|track| track["id"] != "kick" && track["id"] != "hat");
    assert!(!text(&song, 6).contains("drums"));
}
