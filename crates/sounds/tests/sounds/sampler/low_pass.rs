//! Making the sound darker.

use std::f64::consts::{FRAC_1_SQRT_2, PI};

use serde_json::json;

use super::{play, sine};
use crate::{
    measure::{assert_near, peak, sharpness},
    studio::{jump, note},
};

/// The level that is left of a tone.
fn left(hertz: f64, resonance: f64) -> f64 {
    let settings = json!({ "cutoffHz": 1000, "resonance": resonance });
    let audio = play(&sine(hertz), &settings, &[note(0, 1, 60.0)]);
    peak(&audio[24_000..43_000])
}

/// An analogue filter of this kind lets 1 / sqrt(1 + w^4) of a tone through that is w times as
/// high as the cutoff. The digital one does the same with the tangents of both.
#[test]
fn takes_away_what_is_above_the_cutoff() {
    let tangent = |hertz: f64| libm::tan(PI * hertz / 48_000.0);
    for hertz in [100.0, 1000.0, 4000.0, 10_000.0] {
        let times = tangent(hertz) / tangent(1000.0);
        let expected = 1.0 / (1.0 + libm::pow(times, 4.0)).sqrt();
        assert_near(left(hertz, FRAC_1_SQRT_2), expected, 0.005);
    }
}

#[test]
fn makes_the_cutoff_as_loud_as_it_is_told() {
    for resonance in [0.5, 1.0, 4.0] {
        assert_near(left(1000.0, resonance), resonance, 0.01 * resonance);
    }
}

/// The knob takes 2 ms to turn, which is 96 samples. Nothing can then be sharper than a sound that
/// falls from full level to silence in that time.
#[test]
fn moves_without_a_click() {
    for (from, to) in [(20_000.0, 50.0), (50.0, 20_000.0)] {
        let settings = json!({ "cutoffHz": jump(from, 480, to) });
        let audio = play(&sine(100.0), &settings, &[note(0, 960, 60.0)]);
        let sharpest = sharpness(&audio[1000..23_000]);
        assert!(sharpest < 1.0 / 96.0, "{sharpest} from {from} to {to}");
    }
}
