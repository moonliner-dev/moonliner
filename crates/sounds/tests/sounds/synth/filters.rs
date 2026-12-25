//! The two filters.

use std::f64::consts::{FRAC_1_SQRT_2, TAU};

use moonliner_engine::Frame;
use serde_json::{Value, json};

use super::{note, play, render};
use crate::{
    measure::{
        analogue, assert_near, assert_within, butterworth, has_peak, impurity, peak, power,
        sharpness, spectrum, unsqueezed, whole_turns,
    },
    studio::{QUARTER, jump, with},
};

/// Where a spectrum is measured, which is after the filter has settled.
const START: usize = 30_000;

/// How often the notes here go up and down in the window of a spectrum.
const TURNS: usize = 19;

/// A saw, which has all harmonics.
fn saw(settings: &Value) -> Vec<Frame> {
    let saw = json!({ "aPosition": 2.0 / 3.0, "aStart": "same" });
    play(&with(&saw, settings), whole_turns(TURNS))
}

/// How many times louder these settings make each harmonic of a saw, with its frequency.
fn response(settings: &Value) -> Vec<(f64, f64)> {
    let harmonics = |audio: &[Frame]| spectrum(audio, START).into_iter().step_by(TURNS).skip(1);
    let before = saw(&json!({}));
    let after = saw(settings);
    let levels = harmonics(&after).zip(harmonics(&before));
    let frequencies = (1..).map(|k| whole_turns(k * TURNS));
    let heard = frequencies.take_while(|&hertz| hertz < 17_000.0);
    heard
        .zip(levels.map(|(after, before)| after / before))
        .collect()
}

/// The filters of the synth that are also effects, with their names there.
const PASSES: [(&str, &str); 4] = [
    ("lowPass12", "lowPass"),
    ("highPass12", "highPass"),
    ("bandPass", "bandPass"),
    ("notch", "notch"),
];

#[test]
fn sounds_like_the_analogue_filter() {
    for (kind, effect) in PASSES {
        for (cutoff, q) in [(1000.0, 0.5), (3000.0, 8.0)] {
            let settings = json!({
                "filter1Type": kind, "filter1CutoffHz": cutoff, "filter1Resonance": q
            });
            for (hertz, level) in response(&settings) {
                let expected = analogue(effect, q, unsqueezed(hertz) / unsqueezed(cutoff));
                assert_near(level, expected, 0.001);
            }
        }
    }
}

#[test]
fn falls_twice_as_fast_if_it_is_steep() {
    for (kind, effect) in [("lowPass", "lowPass"), ("highPass", "highPass")] {
        for (slope, order) in [("12", 2.0), ("24", 4.0)] {
            let settings = |q: f64| {
                json!({
                    "filter1Type": format!("{kind}{slope}"),
                    "filter1CutoffHz": whole_turns(10 * TURNS),
                    "filter1Resonance": q,
                })
            };
            for (hertz, level) in response(&settings(FRAC_1_SQRT_2)) {
                let ratio = unsqueezed(hertz) / unsqueezed(whole_turns(10 * TURNS));
                assert_near(level, butterworth(effect, order, ratio), 0.001);
            }
            // The tenth harmonic is at the cutoff.
            assert_near(response(&settings(5.0))[9].1, 5.0, 0.01);
        }
    }
}

#[test]
fn rings_like_a_string_at_the_cutoff_and_its_overtones() {
    let ago = 48_000.0 / 700.0;
    let settings = json!({
        "filter1Type": "comb", "filter1CutoffHz": 700, "filter1Resonance": 4
    });
    // Close to half the sample rate, nothing between two samples can be read exactly.
    for (hertz, level) in response(&settings)
        .into_iter()
        .take_while(|(hertz, _)| *hertz < 6000.0)
    {
        // One over the length of 1 - feedback * e^(-i * angle).
        let (sin, cos) = libm::sincos(TAU * hertz / 48_000.0 * ago);
        let expected = 1.0 / libm::hypot(1.0 - 0.8 * cos, 0.8 * sin);
        assert_near(level, expected, 0.05 * expected);
    }
}

/// The formants of the vowels as G. E. Peterson and H. L. Barney measured them.
#[test]
fn speaks_vowels() {
    for (vowel, formants) in [
        (0.0, [730.0, 1090.0, 2440.0]),
        (0.5, [270.0, 2290.0, 3010.0]),
        (1.0, [300.0, 870.0, 2240.0]),
        // Halfway from o to u.
        (0.875, [413.5, 854.9, 2323.4]),
    ] {
        for mouth in [1000.0, 1300.0] {
            let settings = json!({
                "filter1Type": "vowel", "filter1Vowel": vowel, "filter1CutoffHz": mouth
            });
            let harmonics = response(&settings);
            for hertz in formants.map(|hertz| hertz * mouth / 1000.0) {
                assert!(has_peak(&harmonics, hertz), "{vowel} at {hertz} Hz");
            }
        }
    }
}

/// The first formant of a voice is the loudest, and the third the quietest.
#[test]
fn makes_the_deepest_formant_the_loudest() {
    let harmonics = response(&json!({ "filter1Type": "vowel", "filter1Vowel": 0 }));
    let loudest = |from: f64, to: f64| {
        let near = harmonics
            .iter()
            .filter(|(hertz, _)| (from..to).contains(hertz));
        near.fold(0.0, |loudest: f64, (_, level)| loudest.max(*level))
    };
    let formants = [
        loudest(600.0, 850.0),
        loudest(950.0, 1250.0),
        loudest(2200.0, 2700.0),
    ];
    for pair in formants.windows(2) {
        assert!(pair[1] < 0.8 * pair[0], "{formants:?}");
    }
}

#[test]
fn goes_through_both_filters_in_a_row_or_side_by_side() {
    let first = json!({ "filter1Type": "lowPass12", "filter1CutoffHz": 500 });
    let second = json!({ "filter2Type": "highPass12", "filter2CutoffHz": 2000 });
    let both = with(&first, &second);
    let (alone_1, alone_2) = (response(&first), response(&second));
    let in_a_row = response(&both);
    for ((both, one), two) in in_a_row.iter().zip(&alone_1).zip(&alone_2) {
        assert_near(both.1, one.1 * two.1, 1e-4);
    }

    let side_by_side = with(&both, &json!({ "filterRouting": "parallel" }));
    let parts = [&first, &second, &side_by_side].map(saw);
    for ((one, two), both) in parts[0].iter().zip(&parts[1]).zip(&parts[2]) {
        assert_near(both[0], f64::midpoint(one[0], two[0]), 1e-9);
    }
}

const TYPES: [&str; 8] = [
    "lowPass12",
    "lowPass24",
    "highPass12",
    "highPass24",
    "bandPass",
    "notch",
    "comb",
    "vowel",
];

#[test]
fn is_not_late_when_it_is_driven() {
    for kind in TYPES {
        // So little drive changes nothing, but the note is worked out in another way.
        let settings = json!({ "filter1Type": kind, "filter1CutoffHz": 300, "aStart": "same" });
        let plain = play(&settings, 300.0);
        let driven = play(
            &with(&settings, &json!({ "filter1DriveDb": 0.0001 })),
            300.0,
        );
        assert_eq!(plain.len(), driven.len());
        // A single sample would make more of a difference.
        for (plain, driven) in plain.iter().zip(driven) {
            let difference = (driven[0] - plain[0]).abs();
            assert!(difference < 0.03, "{difference} from {kind}");
        }
    }
}

#[test]
fn adds_overtones_and_loudness_when_it_is_driven() {
    let play = |level: f64, drive: f64| {
        let settings = json!({
            "filter1Type": "lowPass12", "filter1CutoffHz": 8000, "filter1DriveDb": drive, "aLevel": level
        });
        spectrum(&play(&settings, whole_turns(TURNS)), START)
    };
    let (clean, driven) = (play(1.0, 0.0), play(1.0, 24.0));
    assert!(clean[3 * TURNS] < 1e-6);
    // The curve gets close to a square wave, whose third harmonic is a third of the note.
    assert_near(driven[3 * TURNS] / driven[TURNS], 1.0 / 3.0, 0.05);
    assert!(driven[2 * TURNS] < 1e-6);
    assert!(play(0.1, 24.0)[TURNS] > 5.0 * play(0.1, 0.0)[TURNS]);
}

#[test]
fn holds_the_resonance_down_when_it_is_driven() {
    let peak_with = |drive: f64| {
        let settings = json!({
            "filter1Type": "lowPass12", "filter1CutoffHz": 1000, "filter1Resonance": 15,
            "filter1DriveDb": drive,
        });
        peak(&play(&settings, 1000.0)[START..])
    };
    assert_near(peak_with(0.0), 15.0, 0.1);
    assert!(peak_with(12.0) < 2.0);
}

#[test]
fn has_no_tones_that_do_not_belong_to_the_note() {
    for kind in ["lowPass12", "lowPass24", "bandPass"] {
        for turns in [39, 171, 341] {
            let settings = json!({
                "aPosition": 2.0 / 3.0, "filter1Type": kind, "filter1CutoffHz": 2000,
                "filter1Resonance": 4, "filter1DriveDb": 12,
            });
            let audio = play(&settings, whole_turns(turns));
            let impurity = impurity(&audio, START, turns);
            assert!(
                impurity < -80.0,
                "{impurity} dB from {kind} with {turns} turns"
            );
        }
    }
}

/// These are the numbers that the filter promises.
#[test]
fn has_few_tones_that_do_not_belong_to_the_note_when_it_is_driven_hard() {
    for (kind, limit) in [
        ("lowPass12", -60.0),
        ("lowPass24", -60.0),
        ("highPass12", -47.0),
    ] {
        for (table, turns) in [("saw", 39), ("square", 171), ("saw", 599), ("square", 599)] {
            let settings = json!({
                "aTable": table, "filter1Type": kind, "filter1CutoffHz": 3000,
                "filter1Resonance": 4, "filter1DriveDb": 24,
            });
            let impurity = impurity(&play(&settings, whole_turns(turns)), START, turns);
            assert!(impurity < limit, "{impurity} dB from {kind} with a {table}");
        }
    }
}

/// What comes back is at full level, just as what goes in. The comb without a drive gets 6 times
/// as loud as that.
#[test]
fn still_rings_when_it_is_driven() {
    let settings = json!({
        "filter1Type": "comb", "filter1CutoffHz": 200, "filter1Resonance": 5,
        "filter1DriveDb": 24,
    });
    assert_within(peak(&play(&settings, 200.0)[START..]), 1.4..2.0);
}

#[test]
fn never_clicks_when_a_knob_jumps() {
    for (kind, drive) in TYPES
        .into_iter()
        .flat_map(|kind| [(kind, 0.0), (kind, 6.0)])
    {
        for (name, from, to) in [
            ("filter1CutoffHz", 20.0, 20_000.0),
            ("filter1CutoffHz", 20_000.0, 20.0),
            ("filter1Resonance", 0.5, 2.0),
            ("filter1DriveDb", 0.0, 6.0),
            ("filter1Vowel", 0.0, 1.0),
        ] {
            let settings =
                json!({ "filter1Type": kind, "filter1DriveDb": drive, "aStart": "same" });
            let settings = with(&settings, &json!({ name: jump(from, 240, to) }));
            let audio = render(&settings, &[note(0, 360, 100.0)]);
            let sharpness = sharpness(&audio[QUARTER / 4 - 100..]);
            assert!(
                sharpness < 0.25,
                "{sharpness} from {name} of {kind} at {drive} dB"
            );
        }
    }
}

/// A filter that is sharp holds a lot of the sound around its cutoff. It must not let go of it
/// all at once.
#[test]
fn does_not_burst_when_the_resonance_falls() {
    for (kind, drive) in TYPES
        .into_iter()
        .flat_map(|kind| [(kind, 0.0), (kind, 6.0)])
    {
        let settings = json!({
            "filter1Type": kind, "filter1CutoffHz": 300, "filter1DriveDb": drive,
            "filter1Resonance": jump(20.0, 960, 0.5),
        });
        let audio = play(&settings, 300.0);
        let (before, after) = audio.split_at(QUARTER);
        let loudest = peak(before).max(peak(&after[QUARTER / 2..]));
        assert!(peak(after) < 1.25 * loudest, "{} from {kind}", peak(after));
    }
}

#[test]
fn stays_calm_however_wildly_it_is_moved() {
    let keys = (0..960_u32)
        .map(|at| json!({ "at": 2 * at, "value": if at % 2 == 0 { 20 } else { 20_000 }, "ease": "hold" }));
    let wild = json!({ "keys": keys.collect::<Vec<_>>() });
    for (kind, drive) in TYPES
        .into_iter()
        .flat_map(|kind| [(kind, 0.0), (kind, 24.0)])
    {
        let settings = json!({
            "filter1Type": kind, "filter1Resonance": 20, "filter1DriveDb": drive,
            "filter1CutoffHz": wild, "aPosition": 1,
        });
        let audio = render(&settings, &[note(0, 1920, 100.0)]);
        assert!(peak(&audio) < 25.0, "{} from {kind}", peak(&audio));
        assert!(power(&audio[..2 * QUARTER]) > 1e-4, "{kind} is silent");
    }
}
