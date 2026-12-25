//! The low-pass, high-pass, band-pass and notch filters.

use std::f64::consts::{FRAC_1_SQRT_2, PI, TAU};

use serde_json::{Value, json};

use crate::{
    measure::{
        analogue, assert_rings_out, burst, butterworth, db, is_silent, peak, response, unsqueezed,
    },
    studio::{SONG, jump, late_click, noise, play_through, sine},
};

const NAMES: [&str; 4] = ["lowPass", "highPass", "bandPass", "notch"];

/// A filter, whose sharpness has the name that producers know it by.
fn filter(name: &str, cutoff: &Value, sharpness: &Value) -> Value {
    let settings = match name {
        "lowPass" | "highPass" => json!({ "cutoffHz": cutoff, "resonance": sharpness }),
        _ => json!({ "cutoffHz": cutoff, "q": sharpness }),
    };
    json!({ "name": name, "settings": settings })
}

#[test]
fn sounds_like_the_analogue_filter() {
    let heard = [30.0, 200.0, 900.0, 1000.0, 1100.0, 5000.0, 15_000.0];
    for name in NAMES {
        for (cutoff, q) in [(1000.0, 0.5), (1000.0, 8.0), (150.0, 2.0), (12_000.0, 3.0)] {
            let filter = filter(name, &json!(cutoff), &json!(q));
            let levels = response(&filter, &heard);
            for (level, hertz) in levels.iter().zip(heard) {
                let expected = analogue(name, q, unsqueezed(hertz) / unsqueezed(cutoff));
                assert!(
                    (level - expected).abs() < 1e-6,
                    "expected {expected}, got {level} at {hertz} Hz from {filter}"
                );
            }
        }
    }
}

#[test]
fn falls_twice_as_fast_if_it_is_steep() {
    let heard = [125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0];
    for name in ["lowPass", "highPass"] {
        for (slope, order) in [("12dB", 2.0), ("24dB", 4.0)] {
            let effect = |resonance: f64| {
                let settings = json!({
                    "cutoffHz": 1000, "slope": slope, "resonance": resonance
                });
                json!({ "name": name, "settings": settings })
            };
            for (level, hertz) in response(&effect(FRAC_1_SQRT_2), &heard).iter().zip(heard) {
                let ratio = unsqueezed(hertz) / unsqueezed(1000.0);
                let expected = butterworth(name, order, ratio);
                assert!((level - expected).abs() < 1e-6, "{name} at {hertz} Hz");
            }
            let at_cutoff = response(&effect(5.0), &[1000.0])[0];
            assert!((at_cutoff - 5.0).abs() < 1e-6, "{at_cutoff} at the cutoff");
        }
    }
}

/// Where a knob is that goes up and down by ratio, 480 times a second.
fn wobble(now: f64) -> f64 {
    let way = (now / 100.0).fract();
    let height = if way < 0.5 {
        2.0 * way
    } else {
        2.0 - 2.0 * way
    };
    200.0 * libm::pow(10.0, height)
}

/// A curve with a key on every other tick, which is every 50 samples.
fn on_every_other_tick(values: [f64; 2], ease: &str) -> Value {
    let keys =
        (0..1920_usize).map(|i| json!({ "at": 2 * i, "value": values[i % 2], "ease": ease }));
    json!({ "keys": keys.collect::<Vec<_>>() })
}

/// A producer can sweep a cutoff faster than the ear can follow. The analogue filter is then
/// described by two differential equations, which are solved here in very small steps.
#[test]
fn moves_like_the_analogue_filter() {
    const STEPS: u32 = 8;
    let tone = |now: f64| libm::sin(TAU * 300.0 * now / 48_000.0);
    // How fast what is around the cutoff and what is below it change, in one sample.
    let slope = |now: f64, [band, low]: [f64; 2]| {
        let speed = TAU * wobble(now) / 48_000.0;
        [speed * (tone(now) - band / 2.0 - low), speed * band]
    };
    let mut state = [0.0; 2];
    let mut expected = Vec::new();
    for step in 0..9600 * STEPS {
        let now = f64::from(step) / f64::from(STEPS);
        if step % STEPS == 0 {
            expected.push(state);
        }
        // The classic Runge-Kutta method.
        let length = 1.0 / f64::from(STEPS);
        let ahead = |by: f64, [band, low]: [f64; 2]| [state[0] + by * band, state[1] + by * low];
        let first = slope(now, state);
        let second = slope(now + length / 2.0, ahead(length / 2.0, first));
        let third = slope(now + length / 2.0, ahead(length / 2.0, second));
        let fourth = slope(now + length, ahead(length, third));
        for (i, value) in state.iter_mut().enumerate() {
            *value += length / 6.0 * (first[i] + 2.0 * second[i] + 2.0 * third[i] + fourth[i]);
        }
    }

    let cutoff = on_every_other_tick([200.0, 2000.0], "linear");
    let play = |name| play_through(&json!([filter(name, &cutoff, &json!(2))]), sine(300.0));
    let (low_pass, band_pass) = (play("lowPass"), play("bandPass"));
    for (i, [band, low]) in expected.into_iter().enumerate() {
        assert!((low_pass[i][0] - low).abs() < 0.02, "low-pass at {i}");
        assert!(
            (band_pass[i][0] - band / 2.0).abs() < 0.02,
            "band-pass at {i}"
        );
    }
}

#[test]
fn stays_calm_however_wildly_it_is_moved() {
    let noise: Vec<_> = noise().take(SONG / 2).collect();
    let cutoff = on_every_other_tick([20.0, 20_000.0], "hold");
    for name in NAMES {
        let filter = filter(name, &cutoff, &json!(20));
        let audio = play_through(&json!([filter]), noise.clone());
        let (during, after) = audio.split_at(SONG / 2);
        // A square wave at the cutoff would bring a filter that stands still to this level.
        assert!(peak(during) < 20.0 * 4.0 / PI, "{name} gets too loud");
        // It must not feed on the movement of the knob either.
        assert!(peak(&after[SONG / 4..]) < 1e-3, "{name} goes on");
    }
}

/// A sharp filter still rings when it is made blunt, and a blunt one holds more sound than a sharp
/// one should.
#[test]
fn does_not_burst_when_its_sharpness_jumps() {
    for name in NAMES {
        for hertz in [700.0, 1000.0, 1400.0] {
            for (from, to) in [(8.0, 0.7), (0.7, 8.0)] {
                let filter = filter(name, &json!(1000), &jump(from, 1920, to));
                let burst = db(burst(&filter, hertz));
                assert!(burst < 0.2, "{name} at {hertz} Hz bursts by {burst} dB");
            }
        }
    }
}

#[test]
fn keeps_the_speakers_apart() {
    for name in NAMES {
        let audio = play_through(&json!([{ "name": name }]), vec![[0.0, 1.0]]);
        assert!(audio.iter().all(|frame| frame[0] == 0.0), "{name}");
        assert!(audio[1][1] != 0.0, "{name}");
    }
}

#[test]
fn rings_out_after_the_song() {
    for name in NAMES {
        // From 16 milliseconds to more than a second.
        for (cutoff, sharpness) in [(100.0, 0.7), (100.0, 4.0), (40.0, 20.0)] {
            assert_rings_out(&filter(name, &json!(cutoff), &json!(sharpness)));
        }
    }
    let steep = json!({ "cutoffHz": 100, "resonance": 4, "slope": "24dB" });
    assert_rings_out(&json!({ "name": "lowPass", "settings": steep }));
    // A blunt filter doesn't ring, but takes long to let go.
    assert_rings_out(&filter("bandPass", &json!(100), &json!(0.2)));
}

#[test]
fn is_not_waited_for_forever() {
    let slow = json!({ "cutoffHz": 20, "resonance": 20, "slope": "24dB" });
    let slow = json!([{ "name": "lowPass", "settings": slow }]);
    assert_eq!(play_through(&slow, late_click()).len(), SONG + 4 * 48_000);
}

/// Numbers that are almost 0 take very long to work with.
#[test]
fn gets_completely_silent() {
    for name in NAMES {
        for cutoff in [30.0, 10_000.0] {
            let filter = filter(name, &json!(cutoff), &json!(0.7));
            let audio = play_through(&json!([filter]), vec![[1.0; 2]]);
            assert!(is_silent(&audio[SONG - 1..]), "{name} never ends");
        }
    }
}
