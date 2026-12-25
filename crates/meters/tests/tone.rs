//! Sounds whose place among the frequencies is known.

#![expect(
    clippy::disallowed_methods,
    reason = "these signals only have to be close"
)]

use std::f64::consts::TAU;

use moonliner_meters::{BANDS, mono_loss, tone};

/// Four seconds of these tones, each with its frequency in hertz and its level on both sides.
#[expect(clippy::cast_possible_truncation, reason = "samples are 32-bit")]
fn tones(parts: &[(f64, [f64; 2])]) -> Vec<[f32; 2]> {
    let frame = |i| {
        let time = f64::from(i) / 48_000.0;
        let waves = parts
            .iter()
            .map(|&(hertz, levels)| levels.map(|level| level * (TAU * hertz * time).sin()));
        waves.fold([0.0; 2], |sum, wave| {
            [sum[0] + wave[0] as f32, sum[1] + wave[1] as f32]
        })
    };
    (0..192_000).map(frame).collect()
}

#[track_caller]
fn assert_near(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "expected {expected}, got {actual}"
    );
}

#[test]
fn puts_each_tone_into_its_own_band() {
    // One tone near each end of each band.
    for (i, band) in BANDS.iter().enumerate() {
        for hertz in [band.hertz.start + 10.0, band.hertz.end - 10.0] {
            let shares = tone(&tones(&[(hertz, [0.1; 2])])).unwrap();
            assert_near(shares[i], 0.0, 0.01);
        }
    }
}

#[test]
fn shares_out_the_power_of_both_sides() {
    // Three tones with 1, 4 and 5 parts of the power. The last is only on one side.
    let sides = |power: f64| [(power / 2.0).sqrt() * 0.1; 2];
    let parts = [
        (100.0, sides(1.0)),
        (1000.0, sides(4.0)),
        (8000.0, [0.0, 5_f64.sqrt() * 0.1]),
    ];
    let shares = tone(&tones(&parts)).unwrap();
    for (band, expected) in [(1, -10.0), (3, -3.98), (5, -3.01)] {
        assert_near(shares[band], expected, 0.01);
    }
}

#[test]
fn covers_a_finished_mix() {
    // The usual shares have to be able to add up to the whole.
    let sum = |shares: [f64; 6]| -> f64 { shares.iter().map(|db| 10_f64.powf(db / 10.0)).sum() };
    assert!(sum(BANDS.map(|band| band.usual.start)) < 1.0);
    assert!(sum(BANDS.map(|band| band.usual.end)) > 1.0);
    for (low, high) in BANDS.iter().zip(&BANDS[1..]) {
        assert_near(low.hertz.end, high.hertz.start, 0.0);
    }
}

#[test]
fn loses_what_the_sides_do_not_share() {
    for (sides, expected) in [([0.1, 0.1], 0.0), ([0.1, 0.0], 3.01), ([0.1, -0.05], 10.0)] {
        let loss = mono_loss(&tones(&[(1000.0, sides)])).unwrap();
        assert_near(loss, expected, 0.01);
    }
    // Two different tones have nothing in common.
    let apart = tones(&[(500.0, [0.1, 0.0]), (700.0, [0.0, 0.1])]);
    assert_near(mono_loss(&apart).unwrap(), 3.01, 0.05);
    let upside_down = tones(&[(1000.0, [0.1, -0.1])]);
    assert!(mono_loss(&upside_down).unwrap().is_infinite());
}

#[test]
fn has_nothing_to_say_about_silence() {
    for silence in [vec![], vec![[0.0; 2]; 48_000]] {
        assert_eq!((tone(&silence), mono_loss(&silence)), (None, None));
    }
}
