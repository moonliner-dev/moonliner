//! Shakers and tambourines.

use moonliner_engine::Frame;
use serde_json::{Value, json};

use super::{hit, hit_start};
use crate::{
    measure::{assert_within, crest, db, decay, power, samples, share, sides},
    studio::set,
};

/// The maracas of the TR-808 and those in the CC0 collection of Fugue State Audio have most of
/// their power above 4 kHz, a crest factor of 13 to 15 dB, and take 25 to 32 ms to get 20 dB
/// quieter. A shaker that is held loosely takes longer, and its beads stand out more.
#[test]
fn measures_like_recorded_shakers() {
    let audio = hit("shaker", &json!({}), 60.0);
    assert_within(share(&audio, 4000.0..20_000.0), 0.85..0.99);
    assert_within(crest(&audio), 14.0..22.0);
    assert_within(decay(&audio, 20.0), 25.0..60.0);
}

/// A shaker that goes on for long enough to be measured.
fn long() -> Value {
    json!({ "decaySeconds": 3, "variation": 0 })
}

/// How far the levels of all single milliseconds are from each other, where 0 is a steady hiss.
fn roughness(audio: &[Frame]) -> f64 {
    let levels: Vec<_> = audio
        .chunks_exact(48)
        .map(|part| power(part).sqrt())
        .collect();
    let count = f64::from(u32::try_from(levels.len()).expect("it is short"));
    let average = levels.iter().sum::<f64>() / count;
    let squares = levels
        .iter()
        .map(|level| (level - average) * (level - average));
    (squares.sum::<f64>() / count).sqrt() / average
}

#[test]
fn rattles_or_hisses() {
    let rough = |beads: u32| {
        let settings = set(&long(), "beadsPerSecond", beads);
        roughness(&hit_start(300.0, "shaker", &settings, 60.0))
    };
    let (peas, usual, sand) = (rough(100), rough(3000), rough(20_000));
    assert!(peas > 1.4 * usual, "{peas} is hardly rougher than {usual}");
    assert!(usual > 1.4 * sand, "{usual} is hardly rougher than {sand}");
    // The number of beads that can be heard at once is 7 on average, and the hiss itself varies
    // about as much.
    assert_within(sand, 0.1..0.4);
}

#[test]
fn swells_before_it_fades() {
    let settings = set(&set(&long(), "swellSeconds", 0.2), "beadsPerSecond", 20_000);
    let audio = hit_start(1220.0, "shaker", &settings, 60.0);
    let level = |ms: f64| power(&audio[samples(ms - 20.0)..samples(ms + 20.0)]).sqrt();
    assert_within(db(level(50.0) / level(200.0)), -14.0..-9.0);
    assert_within(db(level(100.0) / level(200.0)), -8.0..-4.0);
    // Then it falls by 20 dB in a second.
    assert_within(db(level(1200.0) / level(200.0)), -21.5..-18.5);
}

#[test]
fn has_beads_and_jingles_around_its_tone() {
    for jingles in [0.0, 1.0] {
        let settings = set(&set(&long(), "jingles", jingles), "beadsPerSecond", 5000);
        let near = |hertz: f64, pitch: f64| {
            let settings = set(&settings, "toneHz", hertz);
            let audio = hit_start(500.0, "shaker", &settings, pitch);
            [share(&audio, hertz / 2.0..hertz * 2.0), power(&audio)]
        };
        let [low, quiet] = near(3000.0, 60.0);
        assert_within(low, 0.6..0.98);
        let [high, _] = near(3000.0, 84.0);
        assert!(high < low / 2.0, "note 84 is two octaves higher");
        // Neither the tone nor the jingles change how loud it is by much.
        let [_, loud] = near(8000.0, 60.0);
        assert_within(db(loud / quiet) / 2.0, -4.0..4.0);
    }
}

#[test]
fn spreads_from_left_to_right() {
    let spread = |width: f64| {
        sides(&hit_start(
            500.0,
            "shaker",
            &set(&long(), "width", width),
            60.0,
        ))
    };
    assert!(spread(0.0) < -100.0);
    assert_within(spread(1.0), 2.0..4.0);
}
