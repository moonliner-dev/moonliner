//! Clapping hands.

use serde_json::{Value, json};

use super::hit;
use crate::{
    measure::{assert_within, crest, db, decay, power, samples, share, sides},
    studio::set,
};

/// The claps in the CC0 collection of Fugue State Audio and that of the TR-808 have most of their
/// power between 500 Hz and 4 kHz, a crest factor of 12 to 22 dB, and take 75 to 320 ms to get
/// 20 dB quieter.
#[test]
fn measures_like_recorded_claps() {
    let audio = hit("clap", &json!({}), 60.0);
    assert_within(share(&audio, 500.0..4000.0), 0.7..0.95);
    assert!(share(&audio, 20.0..250.0) < 0.01);
    assert_within(crest(&audio), 14.0..20.0);
    assert_within(decay(&audio, 20.0), 100.0..180.0);
}

fn dry(hands: u32) -> Value {
    json!({ "hands": hands, "spreadSeconds": 0.0301, "driveDb": 0, "variation": 0 })
}

#[test]
fn lets_the_hands_clap_one_after_the_other() {
    let clap = |hands: u32| hit("clap", &set(&dry(hands), "decaySeconds", 1), 60.0);
    let level =
        |audio: &[_], from: f64, ms: f64| power(&audio[samples(from)..samples(from + ms)]).sqrt();
    let audio = clap(3);
    // The third hand rings on, and there is no fourth.
    let claps = [0.0, 30.0, 60.0].map(|from| level(&audio, from, 5.0));
    let pauses = [20.0, 50.0, 80.0, 90.0].map(|from| level(&audio, from, 5.0));
    for (clap, pause) in claps.iter().zip(&pauses[..2]) {
        assert_within(db(*pause / *clap), -45.0..-25.0);
    }
    assert_within(db(pauses[2] / claps[2]), -8.0..2.0);
    assert_within(db(pauses[3] / claps[2]), -8.0..2.0);

    let single = clap(1);
    let (first, later) = (level(&single, 0.0, 100.0), level(&single, 500.0, 100.0));
    assert_within(db(later / first), -32.0..-28.0);
}

#[test]
fn colours_the_hands() {
    let near = |hertz: f64, q: f64, pitch: f64| {
        let settings = set(&set(&dry(1), "toneHz", hertz), "q", q);
        let audio = hit("clap", &set(&settings, "decaySeconds", 3), pitch);
        let around = |hertz: f64| share(&audio, hertz * 0.8..hertz * 1.25);
        [around(hertz), around(2.0 * hertz)]
    };
    let [wide, _] = near(1000.0, 1.0, 60.0);
    let [narrow, _] = near(1000.0, 8.0, 60.0);
    assert!(narrow > 2.0 * wide);
    let [below, above] = near(1000.0, 8.0, 72.0);
    assert!(above > 20.0 * below, "note 72 is an octave higher");
}

#[test]
fn is_as_wide_as_it_is_told() {
    let clap = |width: f64| {
        let settings = set(&set(&dry(1), "width", width), "decaySeconds", 2);
        hit("clap", &settings, 60.0)
    };
    let (middle, between, apart) = (clap(0.0), clap(0.5), clap(1.0));
    assert!(sides(&middle) < -100.0);
    // Half of the noise is the same on both sides, and half has nothing in common. Two sounds that
    // have nothing in common differ by 3 dB more than each of them.
    assert_within(sides(&between), -1.0..1.0);
    assert_within(sides(&apart), 2.0..4.0);
    // The clap doesn't get louder by it.
    for wide in [between, apart] {
        assert_within(db(power(&wide) / power(&middle)) / 2.0, -0.8..0.8);
    }
}
