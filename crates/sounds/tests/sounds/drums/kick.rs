//! The bass drum.

use moonliner_engine::Frame;
use serde_json::{Value, json};

use super::{at, hit, hit_start};
use crate::{
    measure::{
        assert_within, crest, db, decay, difference, peak, pitch_at, power, powers, samples, share,
        sharpness, windowed,
    },
    studio::{TICKS, pitch, play, set, with},
};

/// Nothing but the tone.
fn plain() -> Value {
    json!({ "clickLevel": 0, "driveDb": 0, "highCutHz": 20_000, "decaySeconds": 2 })
}

/// The kicks in the CC0 collections of Fugue State Audio, Meadowlark and Sonic Pi have most of
/// their power below 120 Hz, a crest factor of 5 to 14 dB, and take 80 to 500 ms to get 20 dB
/// quieter.
#[test]
fn measures_like_recorded_kicks() {
    let audio = hit("kick", &json!({}), 31.0);
    assert_within(share(&audio, 20.0..120.0), 0.7..0.95);
    assert_within(share(&audio, 1000.0..20_000.0), 1e-5..0.01);
    assert_within(crest(&audio), 7.0..12.0);
    assert_within(decay(&audio, 20.0), 200.0..400.0);
}

#[test]
fn falls_to_the_pitch_of_the_note() {
    // The highest pitch is an octave above the note. Halfway, a curve that falls by 60 dB has
    // fallen by 30.
    let left = (libm::pow(10.0, -1.5) - 0.001) / 0.999;
    for (curve, middle) in [(0.0, 0.5), (1.0, left), (-1.0, 1.0 - left)] {
        let settings = set(&plain(), "dropSemitones", 12);
        let settings = set(&set(&settings, "dropSeconds", 1), "dropCurve", curve);
        let audio = hit("kick", &settings, pitch(440.0));
        assert_within(pitch_at(&audio, 5.0), 840.0..881.0);
        let expected = 440.0 * (1.0 + middle);
        assert_within(pitch_at(&audio, 500.0), expected - 3.0..expected + 3.0);
        assert_within(pitch_at(&audio, 1100.0), 439.9..440.1);
    }
}

#[test]
fn slides_with_the_note() {
    let mut note = at(0, pitch(55.0));
    note["length"] = json!(TICKS);
    note["bend"] = json!({ "keys": [{ "at": 480, "value": 0 }, { "at": 960, "value": 12 }] });
    let audio = play("kick", &set(&plain(), "dropSemitones", 0), &[note]);
    assert_within(pitch_at(&audio, 200.0), 54.9..55.1);
    assert_within(pitch_at(&audio, 700.0), 109.8..110.2);
}

#[test]
fn fades_along_its_curve() {
    let level = |curve: f64, ms: f64| {
        let audio = hit("kick", &set(&plain(), "decayCurve", curve), pitch(1000.0));
        let from = samples(ms);
        db(peak(&audio[from..from + 100]) / peak(&audio))
    };
    assert_within(level(1.0, 1000.0), -30.5..-29.5);
    assert_within(level(0.0, 1000.0), -6.5..-5.5);
    assert_within(level(-1.0, 1000.0), -0.5..0.0);
    assert_within(level(-1.0, 1900.0), -12.0..-9.0);
}

/// The level of the loudest tone that isn't an overtone of the note, below the loudest one that
/// is, in decibels.
fn impurity(drive: f64) -> f64 {
    /// How often the note goes up and down while it is measured. None of the overtones that come
    /// back from above half the sample rate then meet one that belongs to the note.
    const TURNS: usize = 75;
    const WINDOW: usize = 65_536;
    let settings = set(&set(&plain(), "dropSemitones", 0), "decayCurve", -1);
    let settings = set(&set(&settings, "decaySeconds", 10), "driveDb", drive);
    let audio = hit_start(1500.0, "kick", &settings, pitch(75.0 * 48_000.0 / 65_536.0));
    let measured = windowed(&audio[4800..4800 + WINDOW]);
    let (mut overtones, mut others) = (0.0_f64, 0.0_f64);
    let spectrum = powers(&measured);
    for (i, (hertz, power)) in spectrum.into_iter().enumerate().skip(6) {
        let away = (i % TURNS).min(TURNS - i % TURNS);
        if away == 0 {
            overtones = overtones.max(power);
        } else if away > 6 && hertz < 20_000.0 {
            others = others.max(power);
        }
    }
    db(others.sqrt() / overtones.sqrt())
}

#[test]
fn only_adds_overtones_that_belong_to_the_note() {
    for drive in [0.0, 24.0, 48.0] {
        assert_within(impurity(drive), -200.0..-100.0);
    }
}

/// What is above half the sample rate has to be left out, because it would come back as a lower
/// tone.
#[test]
fn plays_only_what_can_be_heard() {
    let level = |hertz: f64| {
        // The pitch stays two octaves above the note for most of its fall.
        let settings = set(&set(&plain(), "dropSemitones", 24), "dropCurve", -1);
        let settings = set(&set(&settings, "dropSeconds", 2), "decayCurve", -1);
        let audio = hit_start(100.0, "kick", &settings, pitch(hertz / 4.0));
        let low = hit_start(100.0, "kick", &settings, pitch(250.0));
        // Any tone clicks when it starts, however high it is.
        let start = samples(10.0);
        db(peak(&audio[start..]) / peak(&low[start..]))
    };
    // The knob for the tone is at 20 kHz, which is where it takes 3 dB away.
    assert_within(level(10_000.0), -1.2..-0.8);
    assert_within(level(18_000.0), -3.1..-2.7);
    assert_within(level(30_000.0), -200.0..-80.0);
    assert_within(level(36_000.0), -200.0..-80.0);
}

/// Everybody lets a bass drum push the speaker out first, so that two of them add up.
#[test]
fn pushes_the_speaker_out_first() {
    let audio = hit("kick", &set(&plain(), "dropSemitones", 0), 31.0);
    // A quarter of a wave of 49 Hz takes 5 ms.
    let [left, right] = audio[samples(5.0)];
    assert_within(left, 0.7..1.0);
    assert_eq!(left, right);
}

#[test]
fn gets_rough_but_not_louder_when_it_is_driven() {
    let driven = |db: f64| hit("kick", &set(&plain(), "driveDb", db), 31.0);
    let (clean, hard) = (driven(0.0), driven(36.0));
    assert_within(db(peak(&hard) / peak(&clean)), -0.5..0.5);
    assert!(power(&hard) > 2.0 * power(&clean));
    // Three times the pitch is the first overtone of a square wave.
    let third = 140.0..152.0;
    assert!(share(&clean[24_000..], third.clone()) < 1e-3);
    assert_within(share(&hard[24_000..], third), 0.03..0.12);
    // A tone that gets darker takes them away again.
    let dark = set(&set(&plain(), "driveDb", 36), "highCutHz", 100);
    let highs = |audio: &[Frame]| share(audio, 500.0..20_000.0);
    assert!(highs(&hit("kick", &dark, 31.0)) < highs(&hard) / 10.0);
}

#[test]
fn clicks_as_loud_and_as_high_as_it_is_told() {
    let click = |level: f64, hertz: f64| {
        let settings = set(&plain(), "clickHz", hertz);
        let play = |level: f64| {
            let settings = set(&settings, "clickLevel", level);
            hit_start(100.0, "kick", &settings, 31.0)
        };
        let (audio, without) = (play(level), play(0.0));
        let pairs = audio.iter().zip(without);
        let click = pairs.map(|(with, without)| [0, 1].map(|side| with[side] - without[side]));
        click.collect::<Vec<_>>()
    };
    let (quiet, loud) = (click(0.25, 3000.0), click(0.5, 3000.0));
    assert_within(db(peak(&loud) / peak(&quiet)), 5.9..6.1);
    assert!(peak(&loud[samples(21.0)..]) < 0.001, "is over after 20 ms");
    // It is about as loud however high it is.
    let loudness = |hertz: f64| power(&click(1.0, hertz)[..samples(10.0)]).sqrt();
    assert_within(loudness(3000.0), 0.05..0.08);
    assert_within(db(loudness(1000.0) / loudness(8000.0)), -2.5..2.5);
    // A filter of this width lets 54 % of its power through within an octave of its frequency, and
    // the noise is so short that it can have quite a bit more or less.
    for hertz in [1000.0, 3000.0, 8000.0] {
        let near = hertz / 2.0..hertz * 2.0;
        assert_within(share(&click(1.0, hertz), near), 0.4..0.85);
    }
}

/// The bass of an 808 slides from one note to the next without another hit.
#[test]
fn ties_notes_that_overlap_if_it_is_told_to() {
    let settings = with(
        &plain(),
        &json!({ "dropSemitones": 0, "mode": "mono", "glideSeconds": 0.1, "stops": "withNote" }),
    );
    let mut notes = [at(0, pitch(55.0)), at(480, pitch(110.0))];
    notes[0]["length"] = json!(960);
    notes[1]["length"] = json!(960);
    let audio = play("kick", &settings, &notes);
    assert_within(pitch_at(&audio, 200.0), 54.9..55.1);
    assert_within(pitch_at(&audio, 300.0), 70.0..85.0);
    assert_within(pitch_at(&audio, 450.0), 109.8..110.2);
    let alone = play("kick", &settings, &notes[..1]);
    let level = |audio: &[_], ms: f64| peak(&audio[samples(ms - 20.0)..samples(ms)]);
    // It has gone on fading, and ends with the second note.
    let fading = level(&audio, 480.0) / level(&alone, 480.0);
    assert_within(fading, 0.95..1.05);
    assert!(level(&audio, 700.0) > 0.1);
    assert_eq!(peak(&audio[samples(750.0)..]), 0.0);
}

#[test]
fn stops_when_it_should() {
    let long = set(&set(&plain(), "dropSemitones", 0), "decayCurve", -1);
    let mut first = at(0, 40.0);
    first["length"] = json!(480);
    let last = at(960, 40.0);
    let notes = [first, last];
    // It is let go after 250 ms, and the next one starts after 500 ms.
    let level = |audio: &[_], ms: f64| peak(&audio[samples(ms - 20.0)..samples(ms)]);
    let ringing = play("kick", &long, &notes);
    assert!(level(&ringing, 480.0) > 0.8);
    let resting = play("kick", &set(&long, "stops", "withNote"), &notes);
    assert!(level(&resting, 240.0) > 0.8);
    assert_eq!(peak(&resting[samples(250.0)..samples(500.0)]), 0.0);

    // The one that is stopped has gone when the next one starts.
    let alone = hit("kick", &long, 40.0);
    assert_eq!(
        difference(&ringing[samples(500.0)..][..9600], &alone[..9600]),
        0.0
    );
    // It fades within 8 ms. A plain tone of 82 Hz has far less than this, and a cut far more.
    assert!(sharpness(&ringing[..samples(500.0)]) < 0.005);
    assert!(sharpness(&resting[..samples(300.0)]) < 0.005);
}
