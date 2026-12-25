//! Large cymbals.

use serde_json::json;

use super::{hit, hit_start};
use crate::{
    measure::{assert_within, crest, decay, loudest, power, samples, share, sides},
    studio::set,
};

/// The seven crashes in the CC0 collections of Fugue State Audio and Freesound have a crest factor
/// of 13 to 21 dB, take 420 to 1210 ms to get 10 dB quieter and 725 to 2210 ms for 20 dB, and have
/// most of their power between 2 and 16 kHz. Those that aren't electronic have 4 to 13 percent of
/// it between 500 Hz and 1 kHz. The cymbal of a TR-808 has a crest factor of 25 dB.
#[test]
fn measures_like_recorded_crashes() {
    let audio = hit("cymbal", &json!({}), 60.0);
    assert_within(share(&audio, 2000.0..16_000.0), 0.7..0.99);
    assert_within(crest(&audio), 17.0..25.0);
    assert_within(decay(&audio, 10.0), 420.0..1210.0);
    assert_within(decay(&audio, 20.0), 725.0..2210.0);
    assert_within(share(&audio, 500.0..1000.0), 0.04..0.13);
}

#[test]
fn has_a_bell() {
    let ride = |hertz: f64, pitch: f64| {
        let settings = json!({ "bellLevel": 1, "bellHz": hertz, "lowCutHz": 9000, "noise": 0 });
        let audio = hit_start(800.0, "cymbal", &set(&settings, "variation", 0), pitch);
        loudest(&audio[4800..], 100.0..20_000.0)
    };
    // The filter picks out the tones of the metal that are closest.
    assert_within(ride(2000.0, 60.0), 1600.0..2400.0);
    assert_within(ride(4000.0, 60.0), 3200.0..4800.0);
    assert_within(ride(2000.0, 72.0), 3200.0..4800.0);
}

#[test]
fn starts_with_the_stick() {
    let start = |level: f64| {
        let settings = json!({ "strikeLevel": level, "variation": 0 });
        let audio = hit_start(320.0, "cymbal", &settings, 60.0);
        let level = |ms: f64| power(&audio[samples(ms)..samples(ms + 20.0)]).sqrt();
        [level(0.0), level(300.0)]
    };
    let ([soft, later], [hard, same]) = (start(0.0), start(1.0));
    // The stick makes the cymbal 2.5 times as loud at first, which has fallen a little by the time
    // that it is measured.
    assert_within(hard / soft, 2.0..2.5);
    assert!((later - same).abs() < 1e-9);
}

#[test]
fn spreads_from_left_to_right() {
    let spread = |noise: f64, width: f64| {
        let settings = json!({ "noise": noise, "width": width, "variation": 0, "decaySeconds": 1 });
        sides(&hit("cymbal", &settings, 60.0))
    };
    for noise in [0.0, 1.0] {
        assert!(spread(noise, 0.0) < -100.0);
        // Two sounds that have nothing in common differ by 3 dB more than each of them.
        assert_within(spread(noise, 1.0), 1.5..4.5);
        assert_within(spread(noise, 0.5), -9.0..4.5);
    }
}
