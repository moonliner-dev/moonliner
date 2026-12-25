//! Repeating a part of the recording.

use std::f64::consts::TAU;

use moonliner_engine::{Frame, Recording};
use serde_json::{Value, json};

use super::{furthest, play, recording, sine};
use crate::{
    measure::{assert_near, last_sound, power, sharpness},
    studio::{SECOND, note, with},
};

/// Repeats the second quarter of a recording for two seconds, at its own pitch.
fn repeat(recorded: &Recording, settings: &Value) -> Vec<Frame> {
    let settings = with(
        &json!({ "loop": "forward", "loopStartSeconds": 0.25, "loopEndSeconds": 0.5 }),
        settings,
    );
    play(recorded, &settings, &[note(0, 3840, 60.0)])
}

/// Its level is different at every place, and so says which one is played.
fn ramp() -> Recording {
    recording(|now| now)
}

/// Whether these places of the ramp are played, by the number of each frame.
#[track_caller]
fn assert_places(audio: &[Frame], place: impl Fn(usize) -> usize) {
    let recorded = ramp();
    for (i, frame) in audio.iter().enumerate().take(2 * SECOND) {
        assert_eq!(*frame, recorded[place(i)].map(f64::from), "frame {i}");
    }
}

#[test]
fn repeats_a_part_exactly() {
    let plain = json!({ "loopCrossfadeSeconds": 0 });
    let (start, length) = (12_000, 12_000);
    let around = |i: usize| i.checked_sub(start).map_or(i, |past| start + past % length);
    assert_places(&repeat(&ramp(), &plain), around);

    let there_and_back = |i: usize| match i.checked_sub(start).map(|past| past % (2 * length)) {
        None => i,
        Some(past) if past < length => start + past,
        Some(past) => start + 2 * length - 1 - past,
    };
    // There is nothing to hide, so the crossfade has no use here.
    let ping_pong = repeat(&ramp(), &json!({ "loop": "pingPong" }));
    assert_places(&ping_pong, there_and_back);

    // The way back starts at the end of the recording, and gets to the end of the loop first.
    let backward = repeat(&ramp(), &with(&plain, &json!({ "direction": "backward" })));
    assert_places(&backward, |i| {
        let start = SECOND / 2;
        SECOND - 1 - i.checked_sub(start).map_or(i, |past| start + past % length)
    });
}

#[test]
fn ends_the_loop_where_the_note_would_stop() {
    let settings = json!({ "loopCrossfadeSeconds": 0, "endSeconds": 0.375 });
    let around = |i: usize| i.checked_sub(12_000).map_or(i, |past| 12_000 + past % 6000);
    assert_places(&repeat(&ramp(), &settings), around);
}

/// Any place where the loop doesn't fit, or where the sound between two samples is read across
/// it in the wrong way, would add other tones.
#[test]
fn plays_a_loop_of_a_tone_as_if_it_never_ended() {
    for semitones in [-5.0, 0.0, 7.0, 24.0] {
        let ratio = libm::exp2(semitones / 12.0);
        let wave = |i: f64| libm::sin(TAU * 1000.0 * ratio * i / 48_000.0);
        for crossfade in [0.0, 0.05, 1.0] {
            let settings = json!({ "semitones": semitones, "loopCrossfadeSeconds": crossfade });
            let audio = repeat(&sine(1000.0), &settings);
            let off = furthest(&audio, 200..2 * SECOND, wave);
            assert!(off < 1e-4, "is off by {off} at {semitones} and {crossfade}");
        }
    }
}

#[test]
fn hides_the_place_where_it_repeats() {
    // The end of the loop is half a turn away from its start.
    let recorded = sine(102.0);
    let sharpest = |crossfade: f64| {
        sharpness(&repeat(
            &recorded,
            &json!({ "loopCrossfadeSeconds": crossfade }),
        ))
    };
    assert!(sharpest(0.0) > 0.01);
    assert!(sharpest(0.05) < 0.001);
}

/// The end and the start of the loop have nothing in common here.
#[test]
fn stays_as_loud_while_it_repeats() {
    let chirp = recording(|now| libm::sin(9e4 * now * now));
    let audio = repeat(&chirp, &json!({ "loopCrossfadeSeconds": 0.1 }));
    let seam = power(&audio[20_400..22_800]);
    assert_near(seam / power(&audio[12_000..19_200]), 1.0, 0.05);
    // At the end of the crossfade, only what comes before the start is left.
    let last = audio[23_999][0];
    assert_near(last, f64::from(chirp[11_999][0]), 0.001);
}

#[test]
fn crossfades_only_with_what_was_recorded() {
    let settings = json!({ "loopStartSeconds": 0, "loopEndSeconds": 0.25 });
    assert_places(&repeat(&ramp(), &settings), |i| i % 12_000);
}

#[test]
fn stops_with_the_note() {
    let settings = json!({ "releaseSeconds": 0.1 });
    let audio = repeat(&recording(|_| 1.0), &settings);
    assert_eq!(last_sound(&audio), 2 * SECOND + 4800 - 1);
}

#[test]
fn repeats_nothing_unless_the_loop_ends_after_it_starts() {
    for end in [0.25, 0.5] {
        let settings = json!({ "loopStartSeconds": 0.5, "loopEndSeconds": end });
        assert_eq!(last_sound(&repeat(&ramp(), &settings)), SECOND - 1);
    }
}
