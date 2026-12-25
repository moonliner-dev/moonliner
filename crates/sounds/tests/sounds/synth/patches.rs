//! Sounds that producers make with a synth, each with what makes it that sound.

use moonliner_engine::Frame;
use serde_json::{Value, json};

use super::{note, render, render_at};
use crate::{
    measure::{WINDOW, assert_near, db, density, peak, power, tone},
    studio::QUARTER,
};

/// The settings of a sound by its name.
pub fn patch(name: &str) -> Value {
    let patches: Value =
        serde_json::from_str(include_str!("../../fixtures/synth.json")).expect("it is JSON");
    assert!(patches[name].is_object(), "there is no {name}");
    patches[name].clone()
}

/// How loud a tone at a frequency is on the left in each piece of this many samples.
fn levels(audio: &[Frame], hertz: f64, piece: usize) -> Vec<f64> {
    audio
        .chunks_exact(piece)
        .map(|piece| tone(piece, hertz)[0])
        .collect()
}

/// How much louder a sound is above a frequency in hertz than below it, in decibels.
fn brightness(audio: &[Frame], start: usize, hertz: f64) -> f64 {
    let audio = &audio[start..start + WINDOW];
    db((density(audio, hertz, 18_000.0) / density(audio, 30.0, hertz)).sqrt())
}

#[test]
fn a_reese_bass_beats_as_fast_as_its_voices_are_apart() {
    let audio = render(&patch("reeseBass"), &[note(0, 3840, 50.0)]);
    let levels = levels(&audio[..4 * QUARTER], 50.0, 1920);
    // The two voices are 40 cents apart.
    let beat = 50.0 * (libm::exp2(20.0 / 1200.0) - libm::exp2(-20.0 / 1200.0));
    let quietest: Vec<_> = (1..levels.len() - 1)
        .filter(|&i| levels[i] < levels[i - 1].min(levels[i + 1]) && levels[i] < 0.2)
        .collect();
    assert_eq!(quietest.len(), 2, "{levels:?}");
    let seconds = f64::from(u32::try_from(quietest[1] - quietest[0]).unwrap()) * 0.04;
    assert_near(seconds, 1.0 / beat, 0.06);
}

#[test]
fn a_sub_bass_has_nothing_but_its_lowest_tone() {
    let audio = render(&patch("subBass"), &[note(0, 1920, 50.0)]);
    let steady = &audio[QUARTER..2 * QUARTER];
    let lowest = tone(steady, 50.0);
    assert_near(lowest[0] * lowest[0] / 2.0 / power(steady), 1.0, 0.001);
}

#[test]
fn a_supersaw_is_wide_and_bright() {
    let audio = render(&patch("supersawLead"), &[note(0, 1920, 440.0)]);
    let steady = &audio[QUARTER / 2..2 * QUARTER];
    // Two speakers that play the same have no difference, and two that have nothing in common
    // are as loud in the difference as each alone.
    let sides: Vec<_> = steady
        .iter()
        .map(|[left, right]| [(left - right) / 2.0_f64.sqrt(); 2])
        .collect();
    assert!(power(&sides) > 0.3 * power(steady));
    assert!(brightness(&audio, QUARTER, 5000.0) > -30.0);
}

#[test]
fn a_pluck_loses_its_highs_in_a_tenth_of_a_second() {
    let audio = render(&patch("pluck"), &[note(0, 960, 220.0)]);
    let highs = |start: usize| {
        let harmonics =
            (10..40_u32).map(|k| tone(&audio[start..start + 960], 220.0 * f64::from(k))[0]);
        harmonics.map(|level| level * level).sum::<f64>().sqrt()
    };
    assert!(db(highs(4800) / highs(200)) < -20.0);
    assert!(peak(&audio[200..1200]) > 0.5);
}

#[test]
fn a_warm_pad_swells_slowly_and_is_dark() {
    let audio = render(&patch("warmPad"), &[note(0, 2880, 220.0)]);
    let level = |start: usize| db(power(&audio[start..start + 4800]).sqrt());
    assert!(level(2400) < level(2 * QUARTER) - 9.0);
    assert!(brightness(&audio, 2 * QUARTER, 3000.0) < -35.0);
    // It is still there half a second after the note.
    assert!(level(4 * QUARTER) > level(2 * QUARTER) - 30.0);
}

#[test]
fn a_talking_bass_says_a_and_i() {
    let audio = render(&patch("talkingBass"), &[note(0, 3840, 110.0)]);
    // The triangle goes up and down once in a second. It is highest after a quarter of that,
    // where the vowel is `i`, and lowest after three quarters, where it is `a`.
    let ratio = |start: usize| {
        let audio = &audio[start - WINDOW / 2..start + WINDOW / 2];
        db((density(audio, 2000.0, 2600.0) / density(audio, 650.0, 1200.0)).sqrt())
    };
    let (i, a) = (ratio(QUARTER / 2), ratio(3 * QUARTER / 2));
    assert!(i > a + 12.0, "{i} and {a}");
}

#[test]
fn a_wobble_bass_repeats_with_every_quarter_note() {
    let audio = render_at(&json!(150), &patch("wobbleBass"), &[note(0, 3840, 80.0)]);
    // The levels of a high harmonic, 16 times in each quarter note. At this tempo, one has
    // 19,200 samples.
    let levels = levels(&audio, 1040.0, 19_200 / 16);
    let (second, third) = (&levels[16..32], &levels[32..48]);
    let loudest = |quarter: &[f64]| (0..16).max_by(|&a, &b| quarter[a].total_cmp(&quarter[b]));
    let (loud, quiet) = (loudest(second), second.iter().copied().fold(1.0, f64::min));
    assert_eq!(loud, loudest(third));
    // The sine opens the filter most after a quarter of its turn.
    assert!(
        loud.is_some_and(|place| (2..7).contains(&place)),
        "{loud:?}"
    );
    assert!(db(quiet / second[loud.unwrap()]) < -20.0);
}

/// A pulse that is up for a quarter of the turn has no fourth harmonic.
#[test]
fn an_eight_bit_lead_is_a_quarter_pulse() {
    let audio = render(&patch("eightBitLead"), &[note(0, 480, 500.0)]);
    let level = |k: u32| tone(&audio[960..960 + 9600], 500.0 * f64::from(k))[0];
    assert_near(level(2) / level(1), 1.0 / 2.0_f64.sqrt(), 0.01);
    assert!(level(4) < 0.01 * level(1));
    assert!(level(5) > 0.1 * level(1));
}

#[test]
fn a_siren_goes_up_and_down() {
    let audio = render(&patch("siren"), &[note(0, 3840, 600.0)]);
    let level = |quarter: usize, semitones: f64| {
        let hertz = 600.0 * libm::exp2(semitones / 12.0);
        tone(&audio[quarter * QUARTER - 1200..][..2400], hertz)[0]
    };
    // One turn takes two seconds. It is highest after half a second, and lowest a second later.
    assert!(level(1, 7.0) > 5.0 * level(1, -7.0));
    assert!(level(3, -7.0) > 5.0 * level(3, 7.0));
}

#[test]
fn a_riser_gets_louder_and_brighter() {
    let audio = render(&patch("noiseRiser"), &[note(0, 3840, 440.0)]);
    let starts = [0, 1, 2, 3].map(|quarter| quarter * QUARTER);
    let power = starts.map(|start| power(&audio[start..start + QUARTER]));
    let brightness = starts.map(|start| brightness(&audio, start, 1500.0));
    assert!(power.is_sorted() && power[3] > 10.0 * power[0]);
    assert!(brightness.is_sorted() && brightness[3] > brightness[0] + 20.0);
}

#[test]
fn a_bell_has_tones_that_are_no_harmonics_and_fade_first() {
    let audio = render(&patch("fmBell"), &[note(0, 3840, 440.0)]);
    let level = |start: usize, times: f64| tone(&audio[start..start + 9600], 440.0 * times)[0];
    // The modulator is 3.5 times as high as the note.
    assert!(level(0, 4.5) > 0.2 * level(0, 1.0));
    assert!(level(0, 2.5) > 0.2 * level(0, 1.0));
    assert!(level(0, 3.0) < 0.05 * level(0, 1.0));
    let later = 3 * QUARTER;
    assert!(level(later, 4.5) / level(later, 1.0) < 0.6 * level(0, 4.5) / level(0, 1.0));
}

#[test]
fn a_stab_is_over_soon() {
    let chord = [220.0, 261.6, 329.6].map(|hertz| note(0, 240, hertz));
    let audio = render(&patch("stab"), &chord);
    let loudest = peak(&audio[..2400]);
    assert!(loudest > 0.3);
    assert!(peak(&audio[240..960]) > 0.5 * loudest);
    assert!(peak(&audio[QUARTER / 4 + 2400..]) < 0.01 * loudest);
}
