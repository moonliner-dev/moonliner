//! The equaliser.

use serde_json::{Value, json};

use crate::{
    measure::{assert_rings_out, burst, db, peak, response, unsqueezed},
    studio::{SONG, jump, late_click, play_through, set, sine},
};

fn equalizer(settings: &Value) -> Value {
    json!({ "name": "equalizer", "settings": settings })
}

/// How many times louder the analogue filter of a band makes a tone, as the W3C Audio EQ
/// Cookbook gives it. `frequency` is 1 at the frequency of the band.
fn analogue(band: &str, db: f64, q: f64, frequency: f64) -> f64 {
    let a = libm::pow(10.0, db / 40.0);
    let above = frequency * frequency;
    let around = frequency * libm::sqrt(a) / q;
    match band {
        "lowShelf" => a * libm::hypot(a - above, around) / libm::hypot(1.0 - a * above, around),
        "highShelf" => a * libm::hypot(1.0 - a * above, around) / libm::hypot(a - above, around),
        _ => {
            libm::hypot(1.0 - above, frequency * a / q)
                / libm::hypot(1.0 - above, frequency / a / q)
        }
    }
}

const HEARD: [f64; 7] = [40.0, 150.0, 400.0, 1000.0, 2500.0, 6000.0, 15_000.0];

#[test]
fn follows_the_audio_eq_cookbook() {
    let bands = [
        ("lowShelf", 120.0),
        ("lowMid", 400.0),
        ("mid", 1000.0),
        ("highMid", 2500.0),
        ("highShelf", 8000.0),
    ];
    let mut all = json!({});
    let mut together = [1.0; HEARD.len()];
    for (band, hertz) in bands {
        for (db, q) in [(-18.0, 3.0), (6.0, 0.7)] {
            let settings = json!({
                format!("{band}Hz"): hertz, format!("{band}GainDb"): db, format!("{band}Q"): q
            });
            let levels = response(&equalizer(&settings), &HEARD);
            for (i, level) in levels.into_iter().enumerate() {
                let frequency = unsqueezed(HEARD[i]) / unsqueezed(hertz);
                let expected = analogue(band, db, q, frequency);
                assert!(
                    (level - expected).abs() < 1e-6,
                    "expected {expected}, got {level} at {} Hz with {settings}",
                    HEARD[i]
                );
                // Below, all bands have the last of these settings at once.
                if db > 0.0 {
                    together[i] *= expected;
                }
            }
            for (name, value) in settings.as_object().expect("it is an object") {
                all[name] = value.clone();
            }
        }
    }
    for (level, expected) in response(&equalizer(&all), &HEARD).iter().zip(together) {
        assert!((level - expected).abs() < 1e-6, "all bands together");
    }
}

#[test]
fn changes_nothing_until_a_band_is_turned() {
    let click = vec![[1.0, -0.5]];
    let audio = play_through(&json!([equalizer(&json!({}))]), click.clone());
    assert_eq!(audio[..SONG], play_through(&json!([]), click));
}

#[test]
fn turns_a_band_while_it_plays() {
    let gain = json!({ "keys": [{ "at": 0, "value": -24 }, { "at": 3840, "value": 24 }] });
    let settings = json!({ "midHz": 1000, "midGainDb": gain });
    let audio = play_through(&json!([equalizer(&settings)]), sine(1000.0));
    // Two waves of the tone at a time, in which the band moves by 0.05 dB.
    for (wave, now) in audio[..SONG].chunks(96).zip(0_u32..).skip(10) {
        let expected = 48.0 * f64::from(now) / 1000.0 - 24.0;
        let level = db(peak(wave));
        assert!(
            (level - expected).abs() < 0.1,
            "{level} dB instead of {expected}"
        );
    }
}

/// A band holds sound, which must not come out all at once when it is made sharper, blunter, louder
/// or quieter.
#[test]
fn does_not_burst_when_its_knobs_jump() {
    for band in ["lowShelf", "lowMid", "highShelf"] {
        let settings = json!({ format!("{band}Hz"): 1000, format!("{band}GainDb"): 12 });
        for (knob, one, other) in [("Q", 0.7, 8.0), ("GainDb", -24.0, 24.0)] {
            for (from, to) in [(one, other), (other, one)] {
                let jump = jump(from, 1920, to);
                let effect = equalizer(&set(&settings, &format!("{band}{knob}"), jump));
                for hertz in [700.0, 1000.0, 1400.0] {
                    let burst = db(burst(&effect, hertz));
                    assert!(
                        burst < 0.2,
                        "{band}{knob} bursts by {burst} dB at {hertz} Hz"
                    );
                }
            }
        }
    }
}

#[test]
fn rings_out_after_the_song() {
    for settings in [
        json!({ "lowMidHz": 100, "lowMidGainDb": 12, "lowMidQ": 2 }),
        json!({ "lowShelfHz": 60, "lowShelfGainDb": 12 }),
        json!({ "highShelfHz": 100, "highShelfGainDb": -12, "highShelfQ": 2 }),
        json!({ "lowMidHz": 50, "lowMidGainDb": 6, "midHz": 50, "midGainDb": 6 }),
    ] {
        assert_rings_out(&equalizer(&settings));
    }
}

#[test]
fn does_not_wait_for_a_band_that_is_never_turned() {
    let settings = json!({ "lowShelfHz": 20, "lowShelfQ": 20 });
    let audio = play_through(&json!([equalizer(&settings)]), late_click());
    assert_eq!(audio.len(), SONG);
}
