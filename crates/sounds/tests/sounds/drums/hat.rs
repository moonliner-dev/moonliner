//! The hi-hat.

use moonliner_engine::Frame;
use serde_json::{Value, json};

use super::{at, hit, hit_start};
use crate::{
    measure::{
        assert_within, crest, db, decay, difference, peak, power, powers, samples, share, windowed,
    },
    studio::{TICKS, jump, play, set},
};

/// A hit that lasts for some ticks.
fn lasting(tick: u32, ticks: u32) -> Value {
    let mut note = at(tick, 60.0);
    note["length"] = json!(ticks);
    note
}

/// The hi-hats of the TR-808 and those in the CC0 collection of Fugue State Audio have almost all
/// of their power above 4 kHz and most of it below 16 kHz. Closed ones have a crest factor of 14 to
/// 24 dB and take 40 to 100 ms to get 20 dB quieter, and open ones 80 to 720 ms.
#[test]
fn measures_like_recorded_hats() {
    let closed = hit("hat", &json!({}), 60.0);
    let open = play("hat", &json!({}), &[lasting(0, 960)]);
    for hat in [&closed, &open] {
        assert_within(share(hat, 4000.0..16_000.0), 0.8..0.97);
        assert!(share(hat, 20.0..2000.0) < 0.001);
        assert_within(crest(hat), 14.0..22.0);
    }
    assert_within(decay(&closed, 20.0), 30.0..60.0);
    assert_within(decay(&open, 20.0), 200.0..300.0);
}

#[test]
fn opens_for_a_long_note() {
    let settings = json!({ "closedDecaySeconds": 0.1, "openDecaySeconds": 1 });
    let is_open = |settings: &Value, ticks: u32| {
        let audio = play("hat", settings, &[lasting(0, ticks)]);
        peak(&audio[samples(150.0)..samples(200.0)]) > 0.01
    };
    assert!(!is_open(&settings, 959));
    assert!(is_open(&settings, 960));
    assert!(!is_open(&set(&settings, "openTicks", 961), 960));
    // How long it rings is taken from the knob when it opens.
    let settings = set(&settings, "openDecaySeconds", jump(1.0, TICKS, 3.0));
    let audio = play("hat", &settings, &[lasting(0, 960), lasting(TICKS, 960)]);
    let (first, second) = audio.split_at(samples(1000.0));
    assert_within(decay(first, 30.0), 450.0..550.0);
    assert_within(decay(second, 30.0), 1350.0..1650.0);
}

#[test]
fn stops_when_the_next_note_starts() {
    let settings = json!({ "openDecaySeconds": 5, "variation": 0 });
    let audio = play("hat", &settings, &[lasting(0, 960), lasting(480, 240)]);
    let alone = play("hat", &settings, &[lasting(0, 240)]);
    let (open, closed) = audio.split_at(samples(250.0));
    assert!(peak(&open[samples(200.0)..samples(240.0)]) > 0.2);
    assert_eq!(difference(&closed[..4800], &alone[..4800]), 0.0);
}

/// The metal alone, ringing for so long that its tones can be told apart.
fn metal(pitch: f64, tune: f64) -> Vec<Frame> {
    let settings = json!({
        "noise": 0, "lowCutHz": 2000, "tuneHz": tune, "openDecaySeconds": 5, "openTicks": 1,
        "variation": 0, "driveDb": 0,
    });
    hit_start(1500.0, "hat", &settings, pitch)
}

/// The pitches of a TR-808 in hertz, by the way the overtones in its recordings are spaced.
const PITCHES: [f64; 6] = [210.2, 284.0, 345.4, 486.2, 558.5, 823.9];

/// The part of the power that no odd overtone of the metal is close to, in decibels. Those are the
/// tones that a square wave has.
fn impurity(audio: &[Frame], times: f64) -> f64 {
    let belongs = |hertz: f64| {
        PITCHES.iter().any(|pitch| {
            let overtones = hertz / (pitch * times);
            let nearest = 2.0 * libm::round((overtones - 1.0) / 2.0) + 1.0;
            (overtones - nearest).abs() * pitch * times < 6.0
        })
    };
    let spectrum = powers(&windowed(&audio[4800..4800 + 65_536]));
    let heard = spectrum.iter().filter(|(hertz, _)| *hertz < 20_000.0);
    let power = |inside: bool| -> f64 {
        let part = heard.clone().filter(|(hertz, _)| belongs(*hertz) == inside);
        part.map(|(_, power)| power).sum()
    };
    db(power(false) / power(true)) / 2.0
}

#[test]
fn rings_like_six_square_waves_and_nothing_else() {
    assert_within(impurity(&metal(60.0, 210.2), 1.0), -200.0..-60.0);
    assert_within(impurity(&metal(60.0, 420.4), 2.0), -200.0..-60.0);
    assert_within(impurity(&metal(72.0, 210.2), 2.0), -200.0..-60.0);
    // At any other pitch, most of the power is somewhere else.
    assert_within(impurity(&metal(60.0, 210.2), 1.1), 0.0..200.0);
}

#[test]
fn is_as_loud_with_metal_as_with_noise() {
    let loudness = |noise: f64, tone: f64| {
        let settings = json!({ "noise": noise, "lowCutHz": tone, "driveDb": 0, "variation": 0 });
        power(&hit("hat", &settings, 60.0)[..samples(50.0)]).sqrt()
    };
    let usual = loudness(0.4, 7000.0);
    for noise in [0.0, 0.5, 1.0] {
        for tone in [3000.0, 7000.0, 12_000.0] {
            assert_within(db(loudness(noise, tone) / usual), -5.0..5.0);
        }
    }
}
