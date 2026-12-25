//! Notes that stop each other, share a voice or slide into each other.

use std::f64::consts::LN_2;

use moonliner_engine::Frame;
use serde_json::{Value, json};

use super::{play, recording, sine};
use crate::{
    measure::{assert_near, last_sound, peak, sharpness},
    studio::{note, with},
};

/// Plays notes with a recording whose level says how many seconds of it have gone by.
fn play_ramp(settings: &Value, notes: &[Value]) -> Vec<Frame> {
    play(&recording(|now| now), settings, notes)
}

/// Whether so many seconds of the recording have gone by at a time in seconds.
#[track_caller]
fn assert_place(audio: &[Frame], seconds: f64, place: f64) {
    let at = usize::try_from(moonliner_engine::samples(seconds)).expect("it is in the song");
    assert_near(audio[at][0], place, 1e-4);
}

#[test]
fn stops_the_notes_before_only_if_it_is_told_to() {
    let level = |mode: &str, ms: usize| {
        // The first two start together, and the third 100 ms later.
        let notes = [note(0, 1, 60.0), note(0, 1, 62.0), note(192, 1, 60.0)];
        let audio = play(&recording(|_| 0.25), &json!({ "mode": mode }), &notes);
        audio[ms * 48][0]
    };
    assert_near(level("poly", 90), 0.5, 0.001);
    assert_near(level("poly", 110), 0.75, 0.001);
    // It fades within 2 ms after the next note has started.
    for (ms, expected) in [(90, 0.5), (101, 0.5), (102, 0.25), (110, 0.25)] {
        assert_near(level("choke", ms), expected, 0.001);
    }
    // Only one note of a chord is played, and the last one starts again.
    for (ms, expected) in [(90, 0.25), (110, 0.25)] {
        assert_near(level("mono", ms), expected, 0.001);
    }
}

#[test]
fn starts_again_after_a_choke() {
    let notes = [note(0, 960, 60.0), note(480, 960, 60.0)];
    let audio = play_ramp(&json!({ "mode": "choke" }), &notes);
    assert_place(&audio, 0.2, 0.2);
    assert_place(&audio, 0.35, 0.1);
}

/// The first would last for four seconds, and the second lasts for a quarter of one.
#[test]
fn is_over_when_the_last_note_is() {
    let notes = [note(0, 1, 36.0), note(480, 1, 84.0)];
    let audio = play_ramp(&json!({ "mode": "choke" }), &notes);
    assert!(audio.len() < 24_100, "{}", audio.len());
}

#[test]
fn never_clicks_when_a_note_stops_another() {
    let notes = [note(0, 1, 60.0), note(480, 1, 60.0)];
    let audio = play(&sine(50.25), &json!({ "mode": "choke" }), &notes);
    // The first one falls from full level to silence in 96 samples.
    assert!(sharpness(&audio[..48_000]) < 1.0 / 96.0 + 0.001);
}

#[test]
fn goes_on_with_a_tied_note() {
    // The second and third notes are an octave higher and lower, and the first is held longest.
    let notes = [
        note(0, 1440, 60.0),
        note(384, 192, 72.0),
        note(768, 192, 48.0),
    ];
    let audio = play_ramp(&json!({ "mode": "mono" }), &notes);
    for (seconds, place) in [(0.2, 0.2), (0.3, 0.4), (0.4, 0.5), (0.5, 0.55), (0.6, 0.65)] {
        assert_place(&audio, seconds, place);
    }
    // It lasts until the recording is over, or until the first note is let go.
    assert_near(count(last_sound(&audio)), 0.95 * 48_000.0, 2.0);
    let audio = play_ramp(&json!({ "mode": "mono", "stops": "withNote" }), &notes);
    assert_near(count(last_sound(&audio)), 0.8 * 48_000.0, 2.0);
    // An octave lower, the last three quarters of the recording take twice as long.
    let lower = [note(0, 960, 60.0), note(480, 960, 48.0)];
    let audio = play_ramp(&json!({ "mode": "mono" }), &lower);
    assert_near(count(last_sound(&audio)), 1.75 * 48_000.0, 2.0);
}

#[test]
fn starts_again_with_a_note_that_is_not_tied() {
    let notes = [note(0, 384, 60.0), note(384, 960, 60.0)];
    let audio = play_ramp(&json!({ "mode": "mono" }), &notes);
    assert_place(&audio, 0.19, 0.19);
    assert_place(&audio, 0.3, 0.1);
}

#[test]
fn slides_from_one_note_to_the_next() {
    let notes = [note(0, 960, 60.0), note(480, 960, 72.0)];
    // It takes half a second to get twice as fast by the same ratio in the same time.
    let slid = |seconds: f64| 0.5 / LN_2 * (libm::exp2(seconds / 0.5) - 1.0);
    let glide = json!({ "mode": "mono", "glideSeconds": 0.5 });
    let audio = play_ramp(&glide, &notes);
    assert_place(&audio, 0.5, 0.25 + slid(0.25));
    assert_place(&audio, 0.7, 0.25 + slid(0.45));

    // With a voice of its own, the second note is an octave down at first.
    let slid_up = |seconds: f64| slid(seconds) / 2.0;
    let choke = with(&glide, &json!({ "mode": "choke", "semitones": -12 }));
    let audio = play_ramp(&choke, &notes);
    assert_place(&audio, 0.6, slid_up(0.35));
    // The recording is half as fast as it was made at first, and as fast after the slide.
    let end = 0.25 + 0.5 + (1.0 - slid_up(0.5));
    assert_near(count(last_sound(&audio)), end * 48_000.0, 3.0);
}

#[test]
fn slides_down_by_any_interval() {
    let notes = [note(0, 960, 60.0), note(480, 960, 53.0)];
    let audio = play_ramp(&json!({ "mode": "mono", "glideSeconds": 0.5 }), &notes);
    // It gets slower by the same ratio in the same time, until it is seven semitones down.
    let octaves = -7.0 / 12.0;
    let slid = |way: f64| 0.5 / (octaves * LN_2) * (libm::exp2(octaves * way) - 1.0);
    assert_place(&audio, 0.5, 0.25 + slid(0.5));
    assert_place(&audio, 0.8, 0.25 + slid(1.0) + 0.05 * libm::exp2(octaves));
}

#[test]
fn never_slides_from_one_note_of_a_chord_to_another() {
    let chord = [note(0, 960, 48.0), note(0, 960, 60.0)];
    let audio = play_ramp(&json!({ "glideSeconds": 0.5 }), &chord);
    assert_place(&audio, 0.3, 0.15 + 0.3);
}

#[test]
fn slides_only_between_tied_notes_if_it_is_told_to() {
    let settings = json!({ "mode": "choke", "glideSeconds": 0.5, "glideMode": "tied" });
    let place = |length: u32| {
        let audio = play_ramp(&settings, &[note(0, length, 48.0), note(480, 960, 60.0)]);
        audio[12_000 + 4800][0]
    };
    assert_near(place(480), 0.1, 1e-4);
    let slid = 0.5 / LN_2 * (libm::exp2(0.1 / 0.5) - 1.0) / 2.0;
    assert_near(place(500), slid, 1e-4);
}

#[test]
fn takes_the_velocity_of_each_tied_note() {
    let mut soft = note(480, 960, 60.0);
    soft["velocity"] = json!(0.5);
    let notes = [note(0, 960, 60.0), soft];
    let audio = play(&recording(|_| 1.0), &json!({ "mode": "mono" }), &notes);
    assert_near(peak(&audio[..12_000]), 1.0, 1e-9);
    assert_near(peak(&audio[12_250..24_000]), 0.25, 1e-9);
    assert!(sharpness(&audio[1..24_000]) < 0.03);
}

fn count(number: usize) -> f64 {
    f64::from(u32::try_from(number).expect("it is small"))
}
