//! Which scores are accepted, and what is said about the rest.

use moonliner_score::{Knob, Meter, Problems, Score, ScoreError, Source, ValidScore};
use serde_json::{Value, json};

const SONG: &str = include_str!("fixtures/song.json");

fn song() -> Score {
    serde_json::from_str(SONG).expect("the fixture has the shape of a score")
}

/// Changes one value in the fixture and returns the problems, one per line.
fn problems_after(pointer: &str, value: Value) -> Vec<String> {
    let mut json: Value = serde_json::from_str(SONG).expect("the fixture is JSON");
    *json
        .pointer_mut(pointer)
        .expect("the fixture has this value") = value;
    match ValidScore::from_json(&json.to_string()) {
        Ok(_) => vec![],
        Err(ScoreError::Invalid(Problems(problems))) => {
            problems.iter().map(ToString::to_string).collect()
        }
        Err(error) => panic!("the score should be readable: {error}"),
    }
}

#[test]
fn accepts_a_score_with_nothing_wrong() {
    let score = ValidScore::from_json(SONG).unwrap();
    assert_eq!(*score, song());
}

/// Each case is a place in the fixture, a wrong value for it, and the only problem that this
/// should cause.
#[track_caller]
fn assert_problems(cases: &[(&str, Value, &str)]) {
    for (pointer, value, expected) in cases {
        assert_eq!(
            problems_after(pointer, value.clone()),
            [*expected],
            "at {pointer}"
        );
    }
}

#[test]
fn explains_wrong_times() {
    assert_problems(&[
        (
            "/meter",
            json!([]),
            "meter: must have a first entry that starts at 0",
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
            "/sections/1/at",
            json!(0),
            "sections[1].at: must be later than the one before",
        ),
        (
            "/sections/1/at",
            json!(17280),
            "sections[1].at: must come before the end of the song",
        ),
        (
            "/markers/0/at",
            json!(17281),
            "markers[0].at: can't be after the end of the song",
        ),
    ]);
}

#[test]
fn explains_wrong_names() {
    let id = "must be lowercase letters and digits, with single hyphens only between them";
    assert_problems(&[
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
            "/markers/0/name",
            json!(""),
            "markers[0].name: must not be empty",
        ),
        (
            "/recordings/0/file",
            json!(""),
            "recordings[0] (rain).file: must not be empty",
        ),
        (
            "/tracks/1/id",
            json!("Low Bass"),
            &format!("tracks[1] (Low Bass).id: {id}"),
        ),
        (
            "/tracks/1/id",
            json!("weather"),
            "audioTracks[0] (weather).id: is already used",
        ),
        (
            "/tracks/1/id",
            json!("master"),
            "tracks[1] (master).id: is the name of the last stop in the mixer",
        ),
        (
            "/tracks/0/instrument/name",
            json!("My/Tone/"),
            "tracks[0] (piano).instrument.name: must look like owner/organ, made of letters and digits with single hyphens only between them",
        ),
        (
            "/buses/0/channel/effects/0/name",
            json!("-/-"),
            "buses[0] (hall).channel.effects[0].name: must look like owner/organ, made of letters and digits with single hyphens only between them",
        ),
    ]);
}

#[test]
fn explains_wrong_notes_and_clips() {
    assert_problems(&[
        (
            "/tracks/0/notes/2/length",
            json!(9601),
            "tracks[0] (piano).notes[2]: must finish by the end of the song",
        ),
        (
            "/tracks/0/notes/2/pitch",
            json!(128),
            "tracks[0] (piano).notes[2].pitch: is 128, but must be from 0 to 127",
        ),
        (
            "/tracks/0/notes/2/velocity",
            json!(1.5),
            "tracks[0] (piano).notes[2].velocity: is 1.5, but must be from 0 to 1",
        ),
        (
            "/tracks/0/notes/2/gainDb",
            json!(25),
            "tracks[0] (piano).notes[2].gainDb: is 25, but must be from -96 to 24",
        ),
        (
            "/tracks/0/notes/1/pitch",
            json!(57),
            "tracks[0] (piano).notes[1]: must start later than the note before, or start with it at a higher pitch",
        ),
        (
            "/audioTracks/0/clips/0/recording",
            json!("snow"),
            "audioTracks[0] (weather).clips[0].recording: is \"snow\", but must be one of the recordings: rain",
        ),
        (
            "/audioTracks/0/clips",
            json!([
                { "at": 960, "length": 1, "recording": "rain" },
                { "at": 959, "length": 1, "recording": "rain" },
            ]),
            "audioTracks[0] (weather).clips[1].at: can't be earlier than the clip before",
        ),
        (
            "/audioTracks/0/clips/0/skipSeconds",
            json!(-1),
            "audioTracks[0] (weather).clips[0].skipSeconds: is -1, but must be from 0 to 3600",
        ),
        (
            "/audioTracks/0/clips/0/length",
            json!(0),
            "audioTracks[0] (weather).clips[0].length: must be at least 1",
        ),
    ]);
}

#[test]
fn explains_wrong_channels() {
    assert_problems(&[
        (
            "/tracks/1/channel/effects/1/sidechain",
            json!("drums"),
            "tracks[1] (low-bass).channel.effects[1].sidechain: is \"drums\", but must be one of the tracks and buses: piano, low-bass, weather, hall",
        ),
        (
            "/tracks/0/channel/gainDb",
            json!(30),
            "tracks[0] (piano).channel.gainDb: is 30, but must be from -96 to 24",
        ),
        (
            "/tracks/0/channel/pan",
            json!(-2),
            "tracks[0] (piano).channel.pan: is -2, but must be from -1 to 1",
        ),
        (
            "/tracks/0/channel/sends/0/to",
            json!("weather"),
            "tracks[0] (piano).channel.sends[0].to: is \"weather\", but must be one of the buses: hall",
        ),
        (
            "/tracks/0/channel/sends/0/gainDb",
            json!(25),
            "tracks[0] (piano).channel.sends[0].gainDb: is 25, but must be from -96 to 24",
        ),
        (
            "/audioTracks/0/channel/output",
            json!("piano"),
            "audioTracks[0] (weather).channel.output: is \"piano\", but must be one of the buses: hall",
        ),
        (
            "/master/gainDb",
            json!(25),
            "master.gainDb: is 25, but must be from -96 to 24",
        ),
    ]);
}

#[test]
fn explains_wrong_knobs() {
    let bend = "tracks[0] (piano).notes[2].bend.keys";
    let cutoff = "tracks[1] (low-bass).channel.effects[0].settings.cutoffHz.keys";
    assert_problems(&[
        (
            "/tempo",
            json!(500),
            "tempo: is 500, but must be from 20 to 400",
        ),
        (
            "/tempo/keys/1/value",
            json!(10),
            "tempo.keys[1].value: is 10, but must be from 20 to 400",
        ),
        (
            "/tracks/0/notes/2/bend/keys/1/value",
            json!(49),
            &format!("{bend}[1].value: is 49, but must be from -48 to 48"),
        ),
        (
            "/tracks/0/notes/2/bend/keys/1/at",
            json!(2881),
            &format!("{bend}[1].at: is 2881, but must be from 0 to 2880"),
        ),
        (
            "/tracks/0/notes/2/bend/keys/1/at",
            json!(1919),
            &format!("{bend}[1].at: can't be earlier than the key before"),
        ),
        (
            "/tracks/0/notes/2/bend/keys",
            json!([]),
            &format!("{bend}: must have at least one key"),
        ),
        (
            "/tracks/1/channel/effects/0/settings/cutoffHz/keys/0/ease/0",
            json!(1.1),
            &format!("{cutoff}[0].ease: must have four numbers from 0 to 1"),
        ),
    ]);
}

#[test]
fn accepts_songs_of_up_to_an_hour() {
    let mut score = song();
    for bpm in 20..=400 {
        score.tempo = Knob::from(f64::from(bpm));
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
fn accepts_clips_that_start_together() {
    let clip = json!({ "at": 960, "length": 1, "recording": "rain" });
    assert!(problems_after("/audioTracks/0/clips", json!([clip, clip])).is_empty());
}

#[test]
fn accepts_names_with_and_without_an_owner() {
    // Only a library knows which names there are without an owner.
    for name in ["synth", "low_pass", "-", "owner/808-kick"] {
        assert!(problems_after("/tracks/0/instrument/name", json!(name)).is_empty());
    }
    for name in ["/bass", "owner/", "a/b/c", "a/bass@1", "--/-"] {
        let problems = problems_after("/tracks/0/instrument/name", json!(name));
        assert_eq!(problems.len(), 1, "for {name}");
    }
}

#[test]
fn mixes_each_source_after_what_it_hears() {
    let mut song: Value = serde_json::from_str(SONG).unwrap();
    // The piano now listens to the bus that the weather goes to.
    song["tracks"][0]["channel"] =
        json!({ "effects": [{ "name": "compressor", "sidechain": "hall" }] });
    let song = ValidScore::from_json(&song.to_string()).unwrap();
    let order = [
        Source::AudioTrack(0), // The weather goes to the hall,
        Source::Bus(0),        // which the piano listens to,
        Source::Track(0),      // which the bass listens to.
        Source::Track(1),
    ];
    assert_eq!(song.mixing_order(), order);
}

#[test]
fn finds_sound_that_goes_around_in_a_loop() {
    let gate = |id: &str| json!({ "effects": [{ "name": "gate", "sidechain": id }] });
    let cases = [
        // The piano is sent to the hall already.
        ("/buses/0/channel", gate("piano"), None),
        (
            "/buses/0/channel",
            json!({ "output": "hall" }),
            Some(("buses[0] (hall)", "hall to hall")),
        ),
        (
            "/buses/0/channel",
            json!({ "sends": [{ "to": "hall" }] }),
            Some(("buses[0] (hall)", "hall to hall")),
        ),
        (
            "/tracks/0/channel",
            gate("piano"),
            Some(("tracks[0] (piano)", "piano to piano")),
        ),
        // The bass hears the piano already.
        (
            "/tracks/0/channel",
            gate("low-bass"),
            Some(("tracks[1] (low-bass)", "low-bass to piano to low-bass")),
        ),
    ];
    for (pointer, channel, ids) in cases {
        let expected =
            ids.map(|(path, ids)| format!("{path}.channel: sends sound around in a loop: {ids}"));
        let problems = problems_after(pointer, channel);
        assert_eq!(problems, Vec::from_iter(expected), "at {pointer}");
    }
}

#[test]
fn reports_every_problem_at_once() {
    let mut score = song();
    score.version = 7;
    score.tracks[0].channel.pan = Knob::from(f64::NAN);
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
        ["tracks[0] (piano).notes[2]: must finish by the end of the song"]
    );
}

#[test]
fn accepts_hyphens_only_inside_a_track_id() {
    for id in ["a", "808", "low-bass-2"] {
        assert!(problems_after("/tracks/1/id", json!(id)).is_empty());
    }
    for id in ["", "-a", "a-", "a--b", "a_b"] {
        assert_eq!(problems_after("/tracks/1/id", json!(id)).len(), 1, "{id}");
    }
}

#[test]
fn explains_text_that_is_not_a_score() {
    let cases = [
        (
            SONG.replacen("\"pitch\": 57", "\"pitch\": \"A3\"", 1),
            "tracks[0] (piano).notes[0].pitch: invalid type: string \"A3\", expected a MIDI note number such as 60",
        ),
        (
            SONG.replacen("\"velocity\": 0.5", "\"velocity\": \"soft\"", 1),
            "tracks[0] (piano).notes[0].velocity: invalid type: string \"soft\", expected a number",
        ),
        (
            SONG.replacen("[0.6, 0, 0.9, 0.5]", "[0.6, 0, 0.9, null]", 1),
            "tracks[1] (low-bass).channel.effects[0].settings.cutoffHz.keys[0].ease[3]: invalid type: null, expected a number",
        ),
        (
            SONG.replacen("\"length\": 1440", "\"length\": 0.5", 1),
            "tracks[0] (piano).notes[0].length: invalid type: floating point `0.5`, expected a whole number from 0 to 4294967295",
        ),
        (
            SONG.replacen("\"length\": 1440", "\"length\": 4294967296", 1),
            "tracks[0] (piano).notes[0].length: invalid value: integer `4294967296`, expected a whole number from 0 to 4294967295",
        ),
        (
            SONG.replacen("\"version\": 1", "\"version\": \"1\"", 1),
            "version: invalid type: string \"1\", expected a whole number from 0 to 4294967295",
        ),
        (
            SONG.replacen("\"pan\": -0.25", "\"pan\": \"left\"", 1),
            "tracks[0] (piano).channel.pan: invalid type: string \"left\", expected a number or a curve such as { \"keys\": [...] }",
        ),
        (
            SONG.replacen("\"drive\": 0.4", "\"drive\": true", 1),
            "tracks[1] (low-bass).instrument.settings.drive: invalid type: boolean `true`, expected a text, a number or a curve such as { \"keys\": [...] }",
        ),
        (
            SONG.replacen("\"hold\"", "\"bouncy\"", 1),
            "tempo.keys[0].ease: invalid value: string \"bouncy\", expected \"linear\", \"hold\" or four numbers",
        ),
        ("null".to_owned(), "invalid type: null, expected a score"),
        ("{}".to_owned(), "missing field `version`"),
        (
            SONG.trim_end_matches("\n}\n").to_owned(),
            "EOF while parsing",
        ),
        (format!("{SONG}{SONG}"), "trailing characters"),
    ];
    for (json, expected) in cases {
        let error = ValidScore::from_json(&json).unwrap_err().to_string();
        let expected = format!("the score can't be read: {expected}");
        assert!(error.starts_with(&expected), "{error}");
    }
}

/// A field that is misspelt is often missing as well, and both have to be corrected.
#[test]
fn lists_misspelt_fields_with_all_that_is_wrong() {
    let misspelt = SONG.replacen("\"title\"", "\"loud\": 1, \"title\"", 1);
    let misspelt = misspelt.replacen("\"tempo\"", "\"beat\": 1, \"tempo\"", 1);
    let problems = |json: &str| match ValidScore::from_json(json) {
        Err(ScoreError::Invalid(Problems(problems))) => {
            problems.iter().map(ToString::to_string).collect::<Vec<_>>()
        }
        other => panic!("{other:?}"),
    };
    let far = misspelt.replacen("\"pan\": -0.25", "\"pan\": -2", 1);
    let [loud, beat, pan] = &problems(&far)[..] else {
        panic!("there are three");
    };
    assert!(loud.starts_with("loud: unknown field `loud`, expected one of `version`, `title`"));
    assert!(beat.starts_with("beat: unknown field `beat`"), "{beat}");
    assert_eq!(
        pan,
        "tracks[0] (piano).channel.pan: is -2, but must be from -1 to 1"
    );

    let value = misspelt.replacen("\"value\": 9000", "\"valeu\": 9000", 1);
    let keys = "tracks[1] (low-bass).channel.effects[0].settings.cutoffHz.keys[1]";
    let [.., valeu, missing] = &problems(&value)[..] else {
        panic!("there are four");
    };
    assert!(valeu.starts_with(&format!("{keys}.valeu: unknown field `valeu`")));
    assert_eq!(*missing, format!("{keys}: missing field `value`"));

    // Nobody reads thousands of them.
    let many = (0..1000).map(|i| format!("\"field{i}\": 1,"));
    let many = SONG.replacen('{', &format!("{{{}", many.collect::<String>()), 1);
    assert_eq!(problems(&many).len(), 20);
}

#[test]
fn recognises_another_version_even_if_its_fields_differ() {
    let error = ValidScore::from_json(r#"{ "version": 2, "effects": [] }"#).unwrap_err();
    assert_eq!(
        error.to_string(),
        "the score has version 2, but only version 1 can be read"
    );
}

#[test]
fn counts_bars_from_the_time_signature_before() {
    let mut score = song();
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
        let mut score = song();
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

#[test]
fn shortens_a_long_list_of_names() {
    let mut score = song();
    let hall = score.buses[0].clone();
    score.buses = vec![hall; 25];
    for (i, bus) in score.buses.iter_mut().enumerate().skip(1) {
        bus.id = format!("bus-{i}");
    }
    score.tracks[0].channel.sends[0].to = "plate".to_owned();
    let message = score.problems()[0].to_string();
    assert!(message.contains("must be one of the buses: hall, bus-1, "));
    assert!(
        message.contains("bus-19 and 5 more. The closest is "),
        "{message}"
    );
}

/// There can be hundreds of names, and the right one may not be among those that are listed.
#[test]
fn suggests_the_closest_name_if_it_cannot_list_all() {
    let mut score = song();
    let hall = score.buses[0].clone();
    score.buses = vec![hall; 30];
    for (i, bus) in score.buses.iter_mut().enumerate() {
        bus.id = format!("bus-{i}");
    }
    score.buses[28].id = "lead-vocals".to_owned();
    score.buses[29].id = "lead".to_owned();
    score.buses[27].id = "backing-choir".to_owned();
    // A letter is wrong, left out, added or swapped with the next one.
    for typo in ["lead-vocels", "leadvocals", "lead-vocalss", "laed-vocals"] {
        score.tracks[0].channel.sends[0].to = typo.to_owned();
        let message = score.problems()[0].to_string();
        assert!(
            message.ends_with("and 10 more. The closest is lead-vocals"),
            "{message}"
        );
    }
    // `lead` could be made with fewer changes, but this name has all of the wrong one in it.
    score.tracks[0].channel.sends[0].to = "choir".to_owned();
    let message = score.problems()[0].to_string();
    assert!(
        message.ends_with("The closest is backing-choir"),
        "{message}"
    );
}
