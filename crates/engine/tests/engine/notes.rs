//! Notes, and how they move.

use moonliner_engine::{Frame, Recordings};
use serde_json::{Value, json};

use crate::studio::{QUARTER, assert_near, click, peak, render, render_with, song, sounding};

/// Renders one note as a sine wave.
fn play(note: &Value) -> Vec<Frame> {
    let track = json!({ "id": "a", "instrument": { "name": "test/wave" }, "notes": [note] });
    render(&song(&json!({ "tracks": [track] })))
}

/// How often the wave goes up and down in a second, measured over a quarter of one.
fn hertz(audio: &[Frame], from: usize) -> usize {
    let rises = audio[from..from + QUARTER / 2]
        .windows(2)
        .filter(|pair| pair[0][0] < 0.0 && pair[1][0] >= 0.0);
    rises.count() * 4
}

#[test]
fn starts_and_ends_on_the_right_sample() {
    // The tempo is 120 for the first two quarter notes, and then 60.
    let mut song = song(&json!({ "tracks": [{
        "id": "a",
        "instrument": { "name": "test/click" },
        "notes": [{ "at": 2880, "length": 960, "pitch": 69, "velocity": 1 }],
    }] }));
    song["tempo"] = json!({
        "keys": [{ "at": 0, "value": 120, "ease": "hold" }, { "at": 1920, "value": 60 }]
    });
    assert_eq!(sounding(&render(&song)), [4 * QUARTER]);
    song["tracks"][0]["instrument"]["settings"] = json!({ "at": "end" });
    assert_eq!(sounding(&render(&song)), [6 * QUARTER]);
}

/// A song can end on half a sample, where the smallest rounding error moves a note past the
/// end.
#[test]
fn never_loses_the_end_of_the_last_note() {
    for ticks in 1..200 {
        let mut song = song(&json!({ "tracks": [{
            "id": "a",
            "instrument": { "name": "test/click", "settings": { "at": "end" } },
            "notes": [{ "at": 6, "length": ticks, "pitch": 69, "velocity": 1 }],
        }] }));
        song["length"] = json!(6 + ticks);
        song["tempo"] = json!(124.8);
        assert_eq!(sounding(&render(&song)).len(), 1, "after {ticks} ticks");
    }
}

#[test]
fn plays_the_right_pitch() {
    for (pitch, expected) in [(69.0, 440), (57.0, 220), (69.5, 453)] {
        let audio = play(&json!({ "at": 0, "length": 1920, "pitch": pitch, "velocity": 1 }));
        let hertz = hertz(&audio, 1000);
        assert!(hertz.abs_diff(expected) <= 4, "{pitch}: {hertz} Hz");
    }
}

#[test]
fn slides_from_one_pitch_to_another() {
    let audio = play(&json!({
        "at": 960, "length": 2880, "pitch": 69, "velocity": 1,
        "bend": { "keys": [{ "at": 960, "value": 0 }, { "at": 1920, "value": 12 }] },
    }));
    assert!(hertz(&audio, QUARTER + 1000).abs_diff(440) <= 4);
    assert!(hertz(&audio, 3 * QUARTER).abs_diff(880) <= 4);
    // Halfway through the slide it is half an octave up.
    let middle = hertz(&audio, 2 * QUARTER + QUARTER / 4);
    assert!(middle.abs_diff(622) <= 12, "{middle} Hz");
}

#[test]
fn swells_while_a_note_is_held() {
    let audio = play(&json!({
        "at": 960, "length": 2880, "pitch": 69, "velocity": 1,
        "gainDb": { "keys": [{ "at": 0, "value": -40 }, { "at": 1920, "value": 0 }] },
    }));
    // The loudest sample of one wave, so close to these times that the level hardly moves.
    let level = |quarter: usize| peak(&audio[quarter * QUARTER..quarter * QUARTER + 110]);
    assert!((0.1..0.11).contains(&level(2)), "{}", level(2));
    assert_near(level(3), 1.0);
}

#[test]
fn lets_a_note_stop_the_one_before() {
    let hit = |at| json!({ "at": at, "length": 1, "pitch": 42, "velocity": 1 });
    let song = song(&json!({ "tracks": [{
        "id": "hat",
        "instrument": { "name": "test/hat" },
        "notes": [hit(0), hit(240), hit(960)],
    }] }));
    let audio = render(&song);
    let sixteenth = QUARTER / 4;
    // The first is cut short, and the others last for a quarter of a second.
    let expected = (0..3 * sixteenth).chain(QUARTER..QUARTER + 12_000);
    assert_eq!(sounding(&audio), expected.collect::<Vec<_>>());
    assert_eq!(peak(&audio), 1.0);
}

#[test]
fn keeps_playing_until_the_song_is_over() {
    let silence = render(&song(&json!({})));
    assert_eq!(silence.len(), 4 * QUARTER);
    assert_eq!(peak(&silence), 0.0);
}

#[test]
fn plays_a_recording_as_an_instrument() {
    let recording: Vec<[f32; 2]> = vec![[0.5, 0.25]; 100];
    let recordings = Recordings::from([("hit".to_owned(), recording.into())]);
    let mut track = click("a", &json!({}));
    track["instrument"] = json!({
        "name": "test/player", "settings": { "recording": "hit" }
    });
    let song = song(&json!({
        "recordings": [{ "id": "hit", "file": "hit.wav" }], "tracks": [track]
    }));
    let audio = render_with(&song, &[], &recordings).0;
    assert_eq!(
        sounding(&audio),
        (QUARTER..QUARTER + 100).collect::<Vec<_>>()
    );
    assert_eq!(audio[QUARTER], [0.5, 0.25]);
}
