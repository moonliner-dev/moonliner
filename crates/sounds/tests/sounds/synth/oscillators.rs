//! The waves, their pitch and their place.

use serde_json::{Value, json};

use super::{note, play, render};
use crate::{
    measure::{
        WINDOW, assert_near, cents, has_peak, impurity, peak, power, sharpness, spectrum, steps,
        whole_turns,
    },
    studio::{QUARTER, jump},
};

const TABLES: [&str; 6] = ["shapes", "pulse", "vowels", "bells", "organ", "digital"];

/// Where a spectrum is measured, which is after the attack.
const START: usize = 1000;

/// The levels of the first harmonics of a wave, where the loudest is 1.
fn harmonics(table: &str, position: f64) -> Vec<f64> {
    let turns = 19;
    let settings = json!({ "aTable": table, "aPosition": position });
    let spectrum = spectrum(&play(&settings, whole_turns(turns)), START);
    let levels: Vec<_> = spectrum
        .into_iter()
        .step_by(turns)
        .skip(1)
        .take(40)
        .collect();
    let loudest = levels.iter().copied().fold(0.0, f64::max);
    levels.into_iter().map(|level| level / loudest).collect()
}

#[track_caller]
fn assert_harmonics(table: &str, position: f64, expected: impl Fn(u32) -> f64) {
    for (level, k) in harmonics(table, position).into_iter().zip(1..) {
        assert_near(level, expected(k), 0.002);
    }
}

#[test]
fn plays_the_classic_shapes() {
    let odd = |k: u32, level: f64| if k % 2 == 1 { level } else { 0.0 };
    let number = |k: u32| f64::from(k);
    assert_harmonics("shapes", 0.0, |k| f64::from(k == 1));
    assert_harmonics("shapes", 1.0 / 3.0, |k| odd(k, 1.0 / number(k * k)));
    assert_harmonics("shapes", 2.0 / 3.0, |k| 1.0 / number(k));
    assert_harmonics("shapes", 1.0, |k| odd(k, 1.0 / number(k)));
    // Halfway between two waves there is half of each. A square is twice as loud as a saw that
    // reaches the same peak.
    assert_harmonics("shapes", 5.0 / 6.0, |k| {
        (1.0 + odd(k, 2.0)) / 3.0 / number(k)
    });
}

#[test]
fn plays_a_classic_shape_by_its_name() {
    for (table, position) in ["sine", "triangle", "saw", "square"]
        .iter()
        .zip(steps(0.0, 1.0, 4))
    {
        let named = play(&json!({ "aTable": table, "aPosition": 0.5 }), 100.0);
        assert_eq!(
            named,
            play(&json!({ "aPosition": position }), 100.0),
            "{table}"
        );
    }
}

/// The harmonics of a sine that modulates the frequency of another are Bessel functions. These
/// values are from the tables of M. Abramowitz and I. A. Stegun.
#[test]
fn plays_bells_as_frequency_modulation_does() {
    let (j0, j1, j2, j3) = (0.397_150, 0.066_043, 0.364_128, 0.430_171);
    assert_harmonics("bells", 0.0, |k| f64::from(k == 1));
    let levels = harmonics("bells", 1.0);
    for (k, level) in [
        (1, j0),
        (4, j1),
        (6, j1),
        (9, j2),
        (11, j2),
        (14, j3),
        (16, j3),
    ] {
        assert_near(levels[k - 1], level / j3, 0.002);
    }
}

#[test]
fn plays_pulses_of_any_width() {
    for (position, width) in [(0.0, 0.5), (1.0, 0.05)] {
        let level = |k: u32| {
            let k = f64::from(k);
            (libm::sin(std::f64::consts::PI * k * width) / k).abs()
        };
        assert_harmonics("pulse", position, |k| level(k) / level(1));
    }
}

#[test]
fn adds_the_drawbars_of_an_organ() {
    let bars = [1, 2, 3, 4, 5, 6, 8];
    assert_harmonics("organ", 0.0, |k| f64::from(k == 1));
    assert_harmonics("organ", 1.0, |k| f64::from(bars.contains(&k)));
}

#[test]
fn plays_a_sine_in_steps() {
    // The levels of a sine that is held at 6 places in each turn. At a low pitch, there is
    // hardly anything between them.
    let settings = json!({ "aTable": "digital", "aPosition": 18.0 / 21.0 });
    let audio = play(&settings, 20.0);
    let settled = &audio[START..];
    let loudest = libm::sin(std::f64::consts::PI / 3.0);
    let scale = peak(settled) / loudest;
    let on_a_step = |sample: f64| {
        let level = (sample / scale).abs();
        level < 0.1 || (level - loudest).abs() < 0.1
    };
    let on_steps = settled.iter().filter(|frame| on_a_step(frame[0])).count();
    assert!(on_steps > settled.len() * 9 / 10, "{on_steps}");
}

/// The harmonics next to the formants that Peterson and Barney measured are louder than those
/// around them.
#[test]
fn speaks_vowels() {
    let vowels = [
        ("a", [730.0, 1090.0, 2440.0]),
        ("e", [530.0, 1840.0, 2480.0]),
        ("i", [270.0, 2290.0, 3010.0]),
        ("o", [570.0, 840.0, 2410.0]),
        ("u", [300.0, 870.0, 2240.0]),
    ];
    for ((vowel, formants), position) in vowels.into_iter().zip(steps(0.0, 1.0, 5)) {
        // A voice without a mouth gets quieter with each harmonic.
        let harmonics = (1_u32..).map(f64::from).zip(harmonics("vowels", position));
        let harmonics: Vec<_> = harmonics.map(|(k, level)| (110.0 * k, level * k)).collect();
        for hertz in formants {
            assert!(has_peak(&harmonics, hertz), "{vowel} at {hertz} Hz");
        }
    }
}

#[test]
fn has_no_tones_that_do_not_belong_to_the_note() {
    for table in TABLES {
        for turns in [5, 13, 39, 171, 599, 1365, 1707] {
            for position in [0.45, 1.0] {
                let settings = json!({ "aTable": table, "aPosition": position });
                let hertz = whole_turns(turns);
                let audio = render(&settings, &[note(0, 480, hertz)]);
                let impurity = impurity(&audio, START, turns);
                assert!(impurity < -80.0, "{impurity} dB in {table} at {hertz} Hz");
            }
        }
    }
}

#[test]
fn keeps_all_overtones_that_can_be_heard() {
    for turns in (155..305).step_by(6) {
        let settings = json!({ "aPosition": 2.0 / 3.0 });
        let audio = render(&settings, &[note(0, 480, whole_turns(turns))]);
        let spectrum = spectrum(&audio, START);
        for (number, harmonic) in (1_u32..).zip((turns..WINDOW / 2).step_by(turns)) {
            let (level, expected) = (spectrum[harmonic], spectrum[turns] / f64::from(number));
            if whole_turns(harmonic) < 17_000.0 {
                assert_near(level, expected, expected * 0.01);
            }
        }
    }
}

/// The fourth harmonic has no room above 6 kHz. If it went away all at once, a note that slides
/// would click.
#[test]
fn loses_overtones_little_by_little_as_the_pitch_rises() {
    let powers = steps(5300.0, 6100.0, 17).map(|hertz| {
        let settings = json!({ "aPosition": 2.0 / 3.0 });
        let audio = render(&settings, &[note(0, 480, hertz)]);
        power(&audio[START..START + WINDOW])
    });
    let powers: Vec<_> = powers.collect();
    assert!(powers[16] < 0.97 * powers[0]);
    for pair in powers.windows(2) {
        assert!((pair[1] / pair[0] - 1.0).abs() < 0.01, "{pair:?}");
    }
}

#[test]
fn leaves_out_what_no_speaker_can_play() {
    // This would be heard as 23 kHz.
    let audio = play(&json!({ "aSemitones": 12 }), 12_500.0);
    assert!(peak(&audio) < 1e-9);
}

#[test]
fn is_in_tune() {
    for (semitones, turns) in [(0.0, 13), (12.0, 171), (-24.0, 213), (7.02, 341)] {
        let hertz = whole_turns(turns) / libm::exp2(semitones / 12.0);
        for name in ["aSemitones", "semitones"] {
            let audio = play(&json!({ name: semitones }), hertz);
            let cents = cents(&audio, START, turns);
            assert!(cents.abs() < 0.001, "{cents} cents at {hertz} Hz");
        }
    }
}

#[test]
fn slides_with_the_note() {
    let mut note = note(0, 1920, 440.0);
    note["bend"] = json!({ "keys": [{ "at": 0, "value": 0 }, { "at": 480, "value": 12 }] });
    let audio = render(&json!({}), &[note]);
    // An octave above 440 Hz, against the closest tone that fits a window.
    let cents = cents(&audio, QUARTER, 150);
    assert_near(cents, 1200.0 * libm::log2(880.0 / whole_turns(150)), 0.1);
}

#[test]
fn starts_at_a_random_place_that_is_always_the_same() {
    let two = |settings: &Value| {
        let audio = render(settings, &[note(0, 960, 100.0), note(960, 960, 100.0)]);
        // Far from the start, where the release of the first is over.
        [audio[3 * START], audio[QUARTER + 3 * START]].map(|frame| frame[0])
    };
    let random = two(&json!({}));
    assert_eq!(random, two(&json!({ "aStart": "random" })));
    assert!((random[0] - random[1]).abs() > 0.01);

    let same = two(&json!({ "aStart": "same", "aPhase": 0.125 }));
    let expected = libm::sin(std::f64::consts::TAU * (100.0 * 3000.0 / 48_000.0 + 0.125));
    for height in same {
        assert_near(height, expected, 1e-6);
    }
}

#[test]
fn mixes_both_oscillators() {
    let settings = json!({
        "aLevel": 0.5, "aPan": -1, "bLevel": 0.25, "bSemitones": 12, "bPan": 1, "level": 0.8
    });
    let audio = play(&settings, whole_turns(75));
    let left = spectrum(&audio, START);
    let right = spectrum(
        &audio.iter().map(|frame| [frame[1]; 2]).collect::<Vec<_>>(),
        START,
    );
    let side = 2.0_f64.sqrt() * 0.8;
    for (level, expected) in [
        (left[75], 0.5),
        (left[150], 0.0),
        (right[75], 0.0),
        (right[150], 0.25),
    ] {
        assert_near(level, expected * side, 1e-6);
    }
}

#[test]
fn keeps_its_power_as_it_moves_to_a_side() {
    let power_at = |pan: f64| power(&play(&json!({ "pan": pan }), 100.0)[START..]);
    for pan in [-1.0, -0.6, 0.3, 1.0] {
        assert_near(power_at(pan), power_at(0.0), 1e-6);
    }
}

/// Without a dial that takes a moment to turn, each of these would be at least 0.5.
#[test]
fn never_clicks_when_a_knob_jumps() {
    let still = sharpness(&play(&json!({}), 100.0)[START..]);
    for (name, from, to) in [
        ("aLevel", 0.0, 1.0),
        ("level", 1.0, 0.0),
        ("pan", 1.0, -1.0),
        ("aPan", -1.0, 1.0),
        ("aPosition", 0.0, 1.0 / 3.0),
    ] {
        let settings = json!({ name: jump(from, 960, to), "aStart": "same" });
        let audio = play(&settings, 100.0);
        let sharpness = sharpness(&audio[START..]);
        assert!(sharpness < still + 0.025, "{sharpness} from {name}");
        assert!(peak(&audio[QUARTER..]) > 0.0);
    }
}
