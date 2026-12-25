//! Cowbells.

use serde_json::json;

use super::hit;
use crate::{
    measure::{assert_within, crest, db, decay, loudest, power, samples, share},
    studio::set,
};

/// The cowbell of the TR-808 and those in the CC0 collection of Fugue State Audio have two tones,
/// of which one is 1.47 to 1.49 times as high as the other. At least 94 percent of their power is
/// between 400 and 1000 Hz, they have a crest factor of 17 to 20 dB, and they take 80 to 220 ms to
/// get 20 dB quieter.
#[test]
fn measures_like_recorded_cowbells() {
    let audio = hit("cowbell", &json!({}), 60.0);
    let (low, high) = (
        loudest(&audio, 400.0..650.0),
        loudest(&audio, 650.0..1000.0),
    );
    assert_within(high / low, 1.47..1.49);
    assert_within(share(&audio, 400.0..1000.0), 0.94..0.995);
    assert_within(crest(&audio), 17.0..20.0);
    assert_within(decay(&audio, 20.0), 80.0..220.0);
}

/// A melody has to be in tune with the rest of a song.
#[test]
fn plays_an_octave_above_the_note() {
    let settings = json!({ "decaySeconds": 3, "strikeLevel": 0 });
    for (pitch, hertz) in [(48.0, 261.63), (60.0, 523.25), (67.0, 783.99)] {
        let audio = hit("cowbell", &settings, pitch);
        let found = loudest(&audio, hertz * 0.8..hertz * 1.2);
        assert_within(found / hertz, 0.998..1.002);
    }
    let tuned = hit("cowbell", &set(&settings, "tuneHz", 400), 60.0);
    assert_within(loudest(&tuned, 320.0..480.0), 399.0..401.0);
}

#[test]
fn falls_quickly_and_then_slowly() {
    let level = |strike: f64, ms: f64| {
        let audio = hit(
            "cowbell",
            &json!({ "strikeLevel": strike, "driveDb": 0 }),
            60.0,
        );
        db(power(&audio[samples(ms)..samples(ms + 10.0)]).sqrt())
    };
    // Without the stick, the bell falls by 60 dB in 0.8 s.
    assert_within(level(0.0, 400.0) - level(0.0, 0.0), -31.5..-28.5);
    // The recording of a TR-808 is 10 dB quieter after 20 ms, and 17 to 27 dB from 60 to 200 ms.
    assert_within(level(0.8, 20.0) - level(0.8, 0.0), -13.0..-7.0);
    assert_within(level(0.8, 60.0) - level(0.8, 0.0), -20.0..-14.0);
    assert_within(level(0.8, 200.0) - level(0.8, 0.0), -30.0..-24.0);
}
