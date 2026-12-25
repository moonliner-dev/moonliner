//! Playing a recording higher and lower.

use std::f64::consts::TAU;

use moonliner_engine::Frame;
use serde_json::json;

use super::{furthest, play, recording, sine};
use crate::{
    measure::{assert_near, last_sound, peak},
    studio::{SECOND, jump, note},
};

/// 80 dB below full level, which is further down than anybody hears next to the sound.
const UNHEARD: f64 = 1e-4;

/// Full of tones up to half the sample rate, and different on both sides.
#[test]
fn plays_a_recording_as_it_is_at_its_own_pitch() {
    let recorded = recording(|now| libm::sin(9e4 * now * now) * 0.9);
    let expected: Vec<Frame> = recorded.iter().map(|frame| frame.map(f64::from)).collect();
    for tick in [0, 1, 2] {
        let audio = play(&recorded, &json!({}), &[note(tick, 1, 60.0)]);
        // A tick has 25 samples, so these notes start in the middle of a block.
        let (silence, sound) = audio.split_at(25 * tick as usize);
        assert_eq!(peak(silence), 0.0);
        assert_eq!(sound[..SECOND], expected);
    }
    let tuned = json!({ "rootPitch": 50.5, "semitones": -9.5 });
    let audio = play(&recorded, &tuned, &[note(0, 1, 60.0)]);
    assert_eq!(audio[..SECOND], expected);
}

/// The sound has to be at every moment where the same sine wave at another pitch would be. This
/// finds a wrong pitch or level as well as every tone that doesn't belong there.
#[test]
fn moves_a_tone_to_every_pitch_and_adds_nothing() {
    for hertz in [50.0, 1000.0, 7000.0, 20_000.0] {
        let recorded = sine(hertz);
        for semitones in [-24.0, -12.0, -0.3, 0.01, 4.0, 7.0, 12.0, 19.0, 24.0] {
            let ratio = libm::exp2(semitones / 12.0);
            if hertz * ratio > 20_000.0 {
                continue;
            }
            let audio = play(&recorded, &json!({}), &[note(0, 1, 60.0 + semitones)]);
            let wave = |i: f64| libm::sin(TAU * hertz * ratio * i / 48_000.0);
            // The recording starts and ends suddenly, which rings a little on both sides.
            let off = furthest(&audio, 200..11_000, wave);
            assert!(off < UNHEARD, "{hertz} Hz is off by {off} at {semitones}");
            // The right side of the recording is upside down.
            assert!(audio.iter().all(|[left, right]| *left == -right));
        }
    }
}

/// These tones end up above 28 kHz, where the sample rate has no room for them.
#[test]
fn leaves_out_what_gets_too_high() {
    for (hertz, semitones) in [
        (15_000.0, 12.0),
        (7100.0, 24.0),
        (21_000.0, 24.0),
        (9000.0, 21.0),
    ] {
        let audio = play(&sine(hertz), &json!({}), &[note(0, 1, 60.0 + semitones)]);
        let level = peak(&audio[200..11_000]);
        assert!(level < UNHEARD, "{hertz} Hz leaves {level} at {semitones}");
    }
}

#[test]
fn takes_as_long_as_its_pitch_needs() {
    for (semitones, seconds) in [(12.0, 0.5), (0.0, 1.0), (-12.0, 2.0)] {
        let audio = play(
            &recording(|_| 1.0),
            &json!({}),
            &[note(0, 1, 60.0 + semitones)],
        );
        let expected = seconds * 48_000.0 - 1.0;
        assert_near(count(last_sound(&audio)), expected, 1.5);
    }
}

/// The recording is as far along as all the speeds so far add up to.
#[test]
fn slides_with_the_note_and_the_knob() {
    // After a quarter of a second it gets twice as fast, or half as fast.
    for (semitones, speed, end) in [(12.0, 2.0, 30_000.0), (-12.0, 0.5, 84_000.0)] {
        let mut sliding = note(0, 960, 60.0);
        sliding["bend"] = jump(0.0, 480, semitones);
        let bend = play(&sine(500.0), &json!({}), &[sliding]);
        let knob = json!({ "semitones": jump(0.0, 480, semitones) });
        let knob = play(&sine(500.0), &knob, &[note(0, 960, 60.0)]);
        let place = |i: f64| i.min(12_000.0) + (i - 12_000.0).max(0.0) * speed;
        let wave = |i: f64| libm::sin(TAU * 500.0 * place(i) / 48_000.0);
        for audio in [bend, knob] {
            assert!(furthest(&audio, 200..29_900, wave) < UNHEARD);
            assert_near(count(last_sound(&audio)), end, 2.0);
        }
    }
}

fn count(number: usize) -> f64 {
    f64::from(u32::try_from(number).expect("it is small"))
}
