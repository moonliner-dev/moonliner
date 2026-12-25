//! The rim of a drum.

use serde_json::json;

use super::hit;
use crate::{
    measure::{assert_within, crest, db, decay, loudest, peak, samples, share},
    studio::set,
};

/// The rim shot of the TR-808 and those in the CC0 collection of Fugue State Audio have a crest
/// factor of 12 to 17 dB, and most take 9 to 33 ms to get 20 dB quieter.
#[test]
fn measures_like_recorded_rims() {
    let audio = hit("rim", &json!({}), 60.0);
    assert_within(crest(&audio), 9.0..15.0);
    assert_within(decay(&audio, 20.0), 10.0..25.0);
    assert_within(share(&audio, 1000.0..4000.0), 0.6..0.95);
}

#[test]
fn has_a_stick_and_a_shell() {
    let settings = json!({
        "tuneHz": 2000, "shellHz": 500, "shellLevel": 0.5, "decaySeconds": 1, "clickLevel": 0,
        "driveDb": 0, "variation": 0,
    });
    for (pitch, times) in [(60.0, 1.0), (48.0, 0.5)] {
        let audio = hit("rim", &settings, pitch);
        let (shell, stick) = (500.0 * times, 2000.0 * times);
        assert_within(
            loudest(&audio, shell * 0.5..shell * 1.5) / shell,
            0.995..1.005,
        );
        assert_within(
            loudest(&audio, stick * 0.5..stick * 1.5) / stick,
            0.995..1.005,
        );
        let level = |hertz: f64| share(&audio, hertz * 0.8..hertz * 1.2);
        assert_within(db(level(shell) / level(stick)) / 2.0, -6.2..-5.8);
    }
    let claves = hit("rim", &set(&settings, "shellLevel", 0), 60.0);
    assert!(share(&claves, 400.0..600.0) < 1e-3);
    // It falls by 60 dB in a second.
    let level = |ms: f64| peak(&claves[samples(ms)..samples(ms + 10.0)]);
    assert_within(db(level(500.0) / level(0.0)), -31.0..-29.0);
}
