//! Recordings.

use moonliner_engine::{Frame, Recordings};
use serde_json::{Value, json};

use crate::studio::{QUARTER, assert_near, render_with, song, sounding};

/// Renders some clips of a recording that is a second long. Its left side counts the
/// frames, from 1 to 48000, and its right side is always 1.
fn play(clips: &Value) -> Vec<Frame> {
    play_with(&json!([{ "id": "a", "clips": clips }]))
}

fn play_with(audio_tracks: &Value) -> Vec<Frame> {
    let ramp: Vec<[f32; 2]> = (1..=48_000_u16).map(|i| [f32::from(i), 1.0]).collect();
    let recordings = Recordings::from([("ramp".to_owned(), ramp.into())]);
    let song = song(&json!({
        "recordings": [{ "id": "ramp", "file": "ramp.wav" }],
        "audioTracks": audio_tracks,
    }));
    render_with(&song, &[], &recordings).0
}

#[test]
fn plays_a_whole_recording_as_it_is() {
    let audio = play(&json!([{ "at": 960, "length": 2880, "recording": "ramp" }]));
    // The recording is shorter than the clip, and is over after two quarter notes.
    assert_eq!(sounding(&audio), (QUARTER..3 * QUARTER).collect::<Vec<_>>());
    assert_eq!(audio[QUARTER], [1.0, 1.0]);
    assert_eq!(audio[2 * QUARTER], [24_001.0, 1.0]);
    assert_eq!(audio[3 * QUARTER - 1], [48_000.0, 1.0]);
}

#[test]
fn cuts_a_piece_out_without_a_click() {
    let clip = json!({ "at": 960, "length": 960, "recording": "ramp", "skipSeconds": 0.25 });
    let audio = play(&json!([clip]));
    // It fades over 2 ms just before each cut, and is at half level in the middle of that.
    assert_eq!(audio[QUARTER - 97], [0.0; 2]);
    assert_near(audio[QUARTER - 48][1], 0.5);
    assert_eq!(audio[QUARTER], [12_001.0, 1.0]);
    assert_eq!(audio[2 * QUARTER - 96], [35_905.0, 1.0]);
    assert_near(audio[2 * QUARTER - 48][1], 0.5);
    assert_eq!(audio[2 * QUARTER], [0.0; 2]);
}

#[test]
fn sounds_whole_when_it_is_cut_in_two() {
    let whole = json!([{ "at": 960, "length": 1920, "recording": "ramp" }]);
    let halves = json!([
        { "at": 960, "length": 960, "recording": "ramp" },
        { "at": 1920, "length": 960, "recording": "ramp", "skipSeconds": 0.5 },
    ]);
    for (whole, halves) in play(&whole).iter().zip(play(&halves)) {
        assert_near(halves[0], whole[0]);
    }
}

/// The second clip fades in, so it starts just before the first.
#[test]
fn plays_clips_that_start_together() {
    let first = json!({ "at": 960, "length": 960, "recording": "ramp" });
    let second = json!({ "at": 960, "length": 960, "recording": "ramp", "skipSeconds": 0.5 });
    let both = play(&json!([first, second]));
    let alone = (play(&json!([first])), play(&json!([second])));
    for (i, frame) in both.iter().enumerate() {
        assert_near(frame[1], alone.0[i][1] + alone.1[i][1]);
    }
}

/// A look-ahead makes every track that hears it start early, but nothing may sound then.
#[test]
fn starts_the_same_after_a_look_ahead() {
    let play = |effects_of_other: Value| {
        let clip = json!({ "at": 0, "length": 1920, "recording": "ramp", "skipSeconds": 0.5 });
        let effects = json!([
            { "name": "test/echo", "settings": { "seconds": 0.01 } },
            { "name": "test/add-sidechain", "sidechain": "other" },
        ]);
        play_with(&json!([
            { "id": "a", "clips": [clip], "channel": { "effects": effects } },
            { "id": "other", "clips": [], "channel": { "effects": effects_of_other } },
        ]))
    };
    assert_eq!(
        play(json!([{ "name": "test/look-ahead" }])),
        play(json!([]))
    );
}

#[test]
fn plays_clips_over_each_other() {
    let clip = json!({ "at": 0, "length": 1920, "recording": "ramp", "gainDb": -20 });
    let audio = play(&json!([clip, clip]));
    assert_near(audio[1000][1], 0.2);
}

#[test]
fn is_silent_after_the_recording() {
    let clip = json!({ "at": 0, "length": 960, "recording": "ramp", "skipSeconds": 2 });
    assert!(sounding(&play(&json!([clip]))).is_empty());
}
