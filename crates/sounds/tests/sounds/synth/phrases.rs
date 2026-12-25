//! Notes that share a voice or slide into each other.

use moonliner_engine::Frame;
use serde_json::{Value, json};

use super::{note, render};
use crate::{
    measure::{assert_near, db, peak, sharpness},
    studio::{QUARTER, play_through, with},
};

/// The pitch of a plain tone in the 20 ms before a time in ticks, from where it crosses 0.
#[track_caller]
fn assert_pitch(audio: &[Frame], tick: usize, expected: f64) {
    let end = tick * 25;
    let window = (end - 960..end).zip(audio[end - 960..=end].windows(2));
    let rises = window.filter(|(_, pair)| pair[0][0] < 0.0 && pair[1][0] >= 0.0);
    let times = rises.map(|(i, pair)| {
        f64::from(u32::try_from(i).expect("the song is short"))
            + pair[0][0] / (pair[0][0] - pair[1][0])
    });
    let times: Vec<_> = times.collect();
    let turns = f64::from(u32::try_from(times.len()).expect("there are few")) - 1.0;
    let hertz = 48_000.0 * turns / (times[times.len() - 1] - times[0]);
    assert!(
        (hertz / expected - 1.0).abs() < 0.01,
        "{hertz} Hz at {tick}, not {expected}"
    );
}

fn mono(settings: &Value) -> Value {
    with(&json!({ "mode": "mono" }), settings)
}

#[test]
fn plays_one_note_at_a_time() {
    // The second and the third start while the first is held, and are let go before it.
    let notes = [
        note(0, 1440, 400.0),
        note(480, 240, 600.0),
        note(960, 240, 900.0),
    ];
    let audio = render(&mono(&json!({})), &notes);
    for (tick, hertz) in [
        (470, 400.0),
        (710, 600.0),
        (950, 400.0),
        (1190, 900.0),
        (1430, 400.0),
    ] {
        assert_pitch(&audio, tick, hertz);
        assert_near(peak(&audio[(tick - 40) * 25..tick * 25]), 1.0, 0.01);
    }
    // In a chord, the last one is played.
    let audio = render(
        &mono(&json!({})),
        &[note(0, 480, 400.0), note(0, 480, 600.0)],
    );
    assert_pitch(&audio, 470, 600.0);
    let audio = render(&json!({}), &[note(0, 480, 400.0), note(0, 480, 600.0)]);
    assert!(peak(&audio) > 1.5);
}

#[test]
fn ties_notes_that_overlap_and_starts_again_with_the_others() {
    let plucked = mono(&json!({ "decaySeconds": 0.1, "sustain": 0, "releaseSeconds": 0.5 }));
    let level = |second: u32, ticks: u32| {
        let audio = render(&plucked, &[note(0, 960, 400.0), note(second, 960, 400.0)]);
        let from = (second + ticks) as usize * 25;
        peak(&audio[from..from + 240])
    };
    assert!(level(959, 10) < 1e-3, "goes on in silence");
    assert!(level(960, 10) > 0.9, "starts again");
}

#[test]
fn never_clicks_when_a_note_takes_the_voice() {
    let settings = mono(&json!({ "releaseSeconds": 1, "aStart": "same", "attackSeconds": 0.0005 }));
    let steady = sharpness(&render(&settings, &[note(0, 960, 100.0)])[1000..QUARTER]);
    for second in [500, 480, 379] {
        let audio = render(&settings, &[note(0, 480, 100.0), note(second, 480, 130.0)]);
        // The first note is gone 2 ms after the second starts, and the second fades within 1 s.
        let end = (second as usize + 480) * 25;
        assert_near(peak(&audio[end + QUARTER..end + QUARTER + 400]), 0.15, 0.03);
        // The attack rises to full level in 24 samples.
        let sharpness = sharpness(&audio[1000..end]);
        assert!(
            sharpness < 2.0 * steady + 1.0 / 24.0,
            "{sharpness} at {second}"
        );
    }
}

#[test]
fn only_plays_the_new_note_after_it_has_taken_the_voice() {
    let settings = mono(&json!({ "releaseSeconds": 1 }));
    let audio = render(&settings, &[note(0, 480, 400.0), note(480, 480, 20.0)]);
    // The second is so low that what is left of the first would be much sharper.
    let steepness = sharpness(&audio[12_300..14_000]);
    assert!(steepness < 1e-4, "{steepness}");
    let poly = with(&settings, &json!({ "mode": "poly" }));
    let audio = render(&poly, &[note(0, 480, 400.0), note(480, 480, 20.0)]);
    assert!(sharpness(&audio[12_300..14_000]) > 1e-3);
}

#[test]
fn slides_from_one_note_to_the_next() {
    let half_way = 400.0 * 2.0_f64.sqrt();
    for mode in ["mono", "poly"] {
        // The slide takes 480 ticks. The first note has no other to slide from.
        let settings = json!({ "mode": mode, "glideSeconds": 0.25, "releaseSeconds": 0.002 });
        let audio = render(&settings, &[note(0, 480, 400.0), note(480, 960, 800.0)]);
        for (tick, hertz) in [(60, 400.0), (470, 400.0), (736, half_way), (1100, 800.0)] {
            assert_pitch(&audio, tick, hertz);
        }
    }
}

#[test]
fn slides_only_between_tied_notes_if_it_is_told_to() {
    let settings = mono(&json!({ "glideSeconds": 0.25, "glideMode": "tied" }));
    let play = |second| render(&settings, &[note(0, 480, 400.0), note(second, 960, 800.0)]);
    assert_pitch(&play(480), 540, 800.0);
    let half_way = 400.0 * 2.0_f64.sqrt();
    assert_pitch(&play(470), 726, half_way);
    // This also goes for notes that have a voice of their own.
    let poly = with(&settings, &json!({ "mode": "poly", "aLevel": 0.5 }));
    let audio = render(&poly, &[note(0, 480, 400.0), note(470, 960, 800.0)]);
    assert_pitch(&audio, 726, half_way);
}

/// A slide that is interrupted goes on from where it is.
#[test]
fn slides_on_from_wherever_it_is() {
    let settings = mono(&json!({ "glideSeconds": 0.25 }));
    let notes = [
        note(0, 1920, 400.0),
        note(480, 1440, 1600.0),
        note(720, 1200, 800.0),
    ];
    let audio = render(&settings, &notes);
    // It is an octave up when the third note starts, which is where that one is. In the 20 ms
    // before, it is a little lower.
    for (tick, hertz) in [(720, 755.0), (900, 800.0), (1100, 800.0)] {
        assert_pitch(&audio, tick, hertz);
    }
    let mut notes = notes;
    notes[2]["bend"] = json!(-12);
    let audio = render(&settings, &notes);
    for (tick, hertz) in [(976, 400.0 * 2.0_f64.sqrt()), (1300, 400.0)] {
        assert_pitch(&audio, tick, hertz);
    }
}

#[test]
fn takes_the_velocity_and_the_chance_of_each_tied_note() {
    let mut second = note(480, 960, 400.0);
    second["velocity"] = json!(0.5);
    let notes = [note(0, 960, 400.0), second];
    let audio = render(&mono(&json!({ "aStart": "same" })), &notes);
    assert_near(peak(&audio[13_000..14_000]), 0.25, 0.01);
    let steady = sharpness(&audio[1000..11_000]);
    assert!(sharpness(&audio[11_000..13_000]) < 1.5 * steady + 0.011);

    let settings = mono(&json!({ "aLevel": 0.5, "chanceToALevel": 0.5, "velocityToLevel": 0 }));
    let audio = render(&settings, &notes);
    let [before, after] = [peak(&audio[10_000..11_000]), peak(&audio[13_000..14_000])];
    assert!((before - after).abs() > 0.05, "{before} and {after}");
}

/// How loud the loudest moment of a sound is above 1 kHz, in decibels. The first note starts out
/// of hearing.
fn click(audio: &[Frame]) -> f64 {
    #[expect(clippy::cast_possible_truncation, reason = "recordings are 32-bit")]
    let recording = audio.iter().map(|frame| frame.map(|sample| sample as f32));
    let effect = json!({ "name": "highPass", "settings": { "cutoffHz": 1000, "slope": "24dB" } });
    let highs = play_through(&json!([effect]), recording.collect());
    db(peak(&highs[QUARTER / 4..]))
}

/// The lower the note, the easier it is to hear what doesn't belong to it. A fade of 2 ms with
/// corners at its ends would be at -33 dB, and a tied note that changes its level in 2 ms at -28
/// dB.
#[test]
fn plays_a_bass_line_without_clicks() {
    let bass = |more: &Value| with(&mono(&json!({ "aStart": "same" })), more);
    let ringing = bass(&json!({ "releaseSeconds": 0.5, "attackSeconds": 0.02 }));
    for start in [480, 470, 460, 450, 440] {
        let audio = render(&ringing, &[note(0, 430, 55.0), note(start, 480, 65.0)]);
        assert!(click(&audio) < -40.0, "{} dB at {start}", click(&audio));
        let mut soft = note(start, 480, 55.0);
        soft["velocity"] = json!(0.5);
        let audio = render(&bass(&json!({})), &[note(0, 960, 55.0), soft]);
        assert!(
            click(&audio) < -35.0,
            "{} dB if tied at {start}",
            click(&audio)
        );
    }
}
