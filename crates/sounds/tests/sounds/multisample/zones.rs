//! Which recordings a note plays, and how.

use moonliner_engine::{Frame, Recordings};
use serde_json::{Value, json};

use super::{describe, level, note, play};
use crate::measure::assert_near;

/// Recordings whose level says which one it is.
fn recordings() -> Recordings {
    let levels = [("a", 0.1), ("b", 0.2), ("c", 0.4), ("off", 0.8)];
    levels
        .into_iter()
        .map(|(file, at)| (file.to_owned(), level(at)))
        .collect()
}

/// Plays notes on zones, with all notes equally loud.
fn play_zones(zones: &Value, fields: &Value, settings: &Value, notes: &[Value]) -> Vec<Frame> {
    let mut settings = settings.clone();
    settings["velocityToLevel"] = json!(0);
    play(&describe(zones, fields), &recordings(), &settings, notes)
}

/// The level in the middle of a tick, which is 0 after everything has ended.
fn at(audio: &[Frame], tick: usize) -> f64 {
    audio.get(tick * 25 + 12).map_or(0.0, |frame| frame[0])
}

#[test]
fn plays_the_recording_of_each_key() {
    let zones = json!([
        { "file": "a", "rootPitch": 40, "hiKey": 41 },
        { "file": "b", "rootPitch": 45, "loKey": 42, "hiKey": 50 },
    ]);
    // A pitch between two keys belongs to the closest, and nothing is above 50.
    for (pitch, expected) in [
        (0.0, 0.1),
        (41.0, 0.1),
        (41.4, 0.1),
        (41.6, 0.2),
        (50.0, 0.2),
        (51.0, 0.0),
    ] {
        let notes = [note(0, 480, pitch, 1.0)];
        assert_near(
            at(&play_zones(&zones, &json!({}), &json!({}), &notes), 100),
            expected,
            0.001,
        );
    }
}

#[test]
fn plays_each_recording_at_its_pitch_and_level() {
    let zones = json!([
        { "file": "a", "rootPitch": 48, "gainDb": 6.0206 },
        { "file": "c", "rootPitch": 60 },
    ]);
    let audio = play_zones(&zones, &json!({}), &json!({}), &[note(0, 1920, 60.0, 1.0)]);
    // An octave higher, the first is over after half a second.
    assert_near(at(&audio, 900), 0.6, 0.001);
    assert_near(at(&audio, 1000), 0.4, 0.001);
}

#[test]
fn plays_soft_and_hard_recordings() {
    let zones = json!([
        { "file": "a", "rootPitch": 60, "hiVelocity": 0.5 },
        { "file": "b", "rootPitch": 60, "loVelocity": 0.5 },
    ]);
    let level = |velocity: f64, crossfade: f64| {
        let fields = json!({ "velocityCrossfade": crossfade });
        let notes = [note(0, 480, 60.0, velocity)];
        at(&play_zones(&zones, &fields, &json!({}), &notes), 100)
    };
    for (velocity, expected) in [(0.0, 0.1), (0.49, 0.1), (0.5, 0.2), (1.0, 0.2)] {
        assert_near(level(velocity, 0.0), expected, 0.001);
    }
    // The power stays the same while one turns into the other.
    let half = 0.5_f64.sqrt();
    let quarter = 30.0_f64.to_radians();
    let mostly_soft = 0.1 * libm::cos(quarter) + 0.2 * libm::sin(quarter);
    for (velocity, expected) in [
        (0.0, 0.1),
        (0.39, 0.1),
        (0.4 + 0.2 / 3.0, mostly_soft),
        (0.5, 0.3 * half),
        (0.61, 0.2),
        (1.0, 0.2),
    ] {
        assert_near(level(velocity, 0.2), expected, 0.001);
    }
}

#[test]
fn swells_through_the_recordings_while_a_note_is_held() {
    let zones = json!([
        { "file": "a", "rootPitch": 60, "hiVelocity": 0.5 },
        { "file": "c", "rootPitch": 60, "loVelocity": 0.5 },
    ]);
    let rising = json!({ "keys": [{ "at": 0, "value": -1 }, { "at": 1920, "value": 1 }] });
    let audio = play_zones(
        &zones,
        &json!({ "velocityCrossfade": 0.5 }),
        &json!({ "dynamics": rising }),
        &[note(0, 1920, 60.0, 0.5)],
    );
    assert_near(at(&audio, 700), 0.1, 0.001);
    let half = 0.5_f64.sqrt();
    assert!((at(&audio, 960) - 0.5 * half).abs() < 0.002);
    assert_near(at(&audio, 1220), 0.4, 0.001);

    // Without a crossfade it still takes a moment, because a jump would click.
    let jump = json!({ "keys": [
        { "at": 0, "value": -0.4, "ease": "hold" }, { "at": 480, "value": 0.4 }
    ] });
    let notes = [note(0, 1920, 60.0, 0.5)];
    let audio = play_zones(&zones, &json!({}), &json!({ "dynamics": jump }), &notes);
    assert_near(at(&audio, 470), 0.1, 0.001);
    assert_near(at(&audio, 490), 0.4, 0.001);
    let steepest = audio
        .windows(2)
        .take(24_000)
        .map(|pair| (pair[1][0] - pair[0][0]).abs());
    assert!(steepest.fold(0.0, f64::max) < 0.01);
}

#[test]
fn makes_soft_notes_as_quiet_as_the_description_says() {
    let zones = json!([{ "file": "c", "rootPitch": 60 }]);
    for (usual, expected) in [(0.0, 0.4), (0.5, 0.25), (1.0, 0.1)] {
        let instrument = describe(&zones, &json!({ "velocityToLevel": usual }));
        let notes = [note(0, 480, 60.0, 0.5)];
        assert_near(
            at(&play(&instrument, &recordings(), &json!({}), &notes), 100),
            expected,
            0.001,
        );
    }
}

#[test]
fn takes_turns_on_each_key() {
    let zones = json!([
        { "file": "a", "rootPitch": 60, "seqLength": 2, "seqPosition": 1 },
        { "file": "b", "rootPitch": 60, "seqLength": 2, "seqPosition": 2 },
    ]);
    // The other key has turns of its own.
    let keys = [60.0, 62.0, 60.0, 60.0, 62.0];
    let notes: Vec<_> = keys
        .into_iter()
        .zip(0..)
        .map(|(pitch, i)| note(i * 480, 240, pitch, 1.0))
        .collect();
    let audio = play_zones(&zones, &json!({}), &json!({}), &notes);
    let levels: Vec<_> = (0..5).map(|i| at(&audio, i * 480 + 100)).collect();
    for (level, expected) in levels.into_iter().zip([0.1, 0.1, 0.2, 0.1, 0.2]) {
        assert_near(level, expected, 0.001);
    }
}

#[test]
fn repeats_the_loop_until_the_note_ends() {
    let zones = json!([
        { "file": "a", "rootPitch": 60, "loop": { "startSeconds": 0.25, "endSeconds": 0.5 } },
        { "file": "b", "rootPitch": 60 },
    ]);
    let fields = json!({ "envelope": { "releaseSeconds": 0.1, "curve": 0 } });
    let audio = play_zones(&zones, &fields, &json!({}), &[note(0, 3840, 60.0, 1.0)]);
    assert_near(at(&audio, 1900), 0.3, 0.001);
    assert_near(at(&audio, 1940), 0.1, 0.001);
    assert_near(at(&audio, 3800), 0.1, 0.001);
    // It fades within 192 ticks.
    assert_near(at(&audio, 3840 + 96), 0.05, 0.001);
    assert_near(at(&audio, 3840 + 195), 0.0, 0.001);
}

#[test]
fn plays_drums_to_their_end_if_it_is_told_to() {
    let zones = json!([{ "file": "a", "rootPitch": 60 }]);
    let short = [note(0, 100, 60.0, 1.0)];
    let level =
        |fields: Value, settings: Value| at(&play_zones(&zones, &fields, &settings, &short), 1900);
    let (by_itself, with_note) = (
        json!({ "stops": "byItself" }),
        json!({ "stops": "withNote" }),
    );
    assert_near(level(json!({}), json!({})), 0.0, 1e-9);
    assert_near(level(by_itself.clone(), json!({})), 0.1, 0.001);
    assert_near(level(json!({}), by_itself.clone()), 0.1, 0.001);
    assert_near(level(by_itself.clone(), with_note), 0.0, 1e-9);

    // A loop would never end by itself.
    let looped = json!([{
        "file": "a", "rootPitch": 60, "loop": { "startSeconds": 0.25, "endSeconds": 0.5 }
    }]);
    let audio = play_zones(&looped, &by_itself, &json!({}), &short);
    assert!(audio.len() < 48_000);
}

#[test]
fn plays_a_recording_when_the_note_is_let_go() {
    let zones = json!([
        { "file": "a", "rootPitch": 60 },
        { "file": "off", "rootPitch": 48, "trigger": "release" },
    ]);
    let settings = json!({ "releaseSeconds": 0.002, "attackSeconds": 0.05 });
    let audio = play_zones(&zones, &json!({}), &settings, &[note(0, 480, 60.0, 1.0)]);
    assert_near(at(&audio, 470), 0.1, 0.001);
    // It has no attack, and an octave higher it lasts half a second.
    assert_near(audio[480 * 25 + 100][0], 0.8, 0.001);
    assert_near(at(&audio, 480 + 950), 0.8, 0.001);
    assert_near(at(&audio, 480 + 970), 0.0, 0.001);

    // The next note stops it, if it is told to.
    let choke = json!({ "mode": "choke", "releaseSeconds": 0.002 });
    let notes = [note(0, 480, 60.0, 1.0), note(960, 480, 60.0, 1.0)];
    let audio = play_zones(&zones, &json!({}), &choke, &notes);
    assert_near(at(&audio, 950), 0.8, 0.001);
    assert_near(at(&audio, 1000), 0.1, 0.001);
    // This goes for one that hasn't even started.
    let notes = [note(0, 960, 60.0, 1.0), note(480, 1440, 60.0, 1.0)];
    let audio = play_zones(&zones, &json!({}), &choke, &notes);
    assert_near(at(&audio, 1000), 0.1, 0.001);
}

/// The recording of soft notes would last for four seconds.
#[test]
fn is_over_when_all_that_is_heard_is() {
    let zones = json!([
        { "file": "a", "rootPitch": 84, "hiVelocity": 0.5, "trigger": "release" },
        { "file": "b", "rootPitch": 60, "loVelocity": 0.5, "trigger": "release" },
    ]);
    let audio = play_zones(&zones, &json!({}), &json!({}), &[note(0, 480, 60.0, 0.5)]);
    assert!(audio.len() < 60_100, "{}", audio.len());
}

#[test]
fn lets_go_of_the_last_of_some_tied_notes() {
    let zones = json!([
        { "file": "a", "rootPitch": 60, "hiKey": 60 },
        { "file": "off", "rootPitch": 48, "hiKey": 60, "trigger": "release" },
        { "file": "c", "rootPitch": 72, "loKey": 61, "trigger": "release" },
    ]);
    let settings = json!({ "mode": "mono", "glideSeconds": 1, "releaseSeconds": 0.002 });
    let notes = [note(0, 240, 60.0, 1.0), note(120, 360, 72.0, 1.0)];
    let audio = play_zones(&zones, &json!({}), &settings, &notes);
    assert_near(at(&audio, 300), 0.1, 0.001);
    // It is played at its own pitch, and so lasts a second.
    assert_near(at(&audio, 480 + 1900), 0.4, 0.001);
    assert_near(at(&audio, 480 + 1925), 0.0, 0.001);
}
