//! Every knob of every sound.

use std::{cell::OnceCell, ops::Range};

use moonliner_engine::{Description, Frame, Moves, Recordings, Values};
use serde_json::{Value, json};

use crate::{
    measure::{difference, peak, sharpness},
    studio::{
        QUARTER, jump, noise, note, play_start, play_through_in, render_song, set, silent_kick,
        sine_at, solo, with,
    },
};

/// A sound, the settings that make its knobs matter, and two values for each knob.
type Row = (&'static str, Value, Vec<Knob>);
type Knob = (String, f64, f64);

fn row(name: &'static str, settings: Value, knobs: &[(&str, f64, f64)]) -> Row {
    let knobs = knobs.iter();
    let knobs = knobs.map(|&(knob, from, to)| (knob.to_owned(), from, to));
    (name, settings, knobs.collect())
}

fn tone_rows() -> Vec<Row> {
    let cutoff = ("cutoffHz", 500.0, 3000.0);
    let pass = [cutoff, ("resonance", 0.5, 4.0)];
    let band = [cutoff, ("q", 0.5, 4.0)];
    let bands = json!({
        "lowShelfGainDb": 9, "lowMidGainDb": -9, "midGainDb": 9, "highMidGainDb": -9,
        "highShelfGainDb": 9,
    });
    vec![
        row("lowPass", json!({}), &pass),
        row("highPass", json!({ "slope": "24dB" }), &pass),
        row("bandPass", json!({}), &band),
        row("notch", json!({}), &band),
        row(
            "equalizer",
            bands,
            &[
                ("lowShelfHz", 60.0, 300.0),
                ("lowShelfGainDb", -6.0, 6.0),
                ("lowShelfQ", 0.5, 2.0),
                ("lowMidHz", 300.0, 800.0),
                ("lowMidGainDb", -6.0, 6.0),
                ("lowMidQ", 0.5, 4.0),
                ("midHz", 800.0, 2000.0),
                ("midGainDb", -6.0, 6.0),
                ("midQ", 0.5, 4.0),
                ("highMidHz", 2000.0, 5000.0),
                ("highMidGainDb", -6.0, 6.0),
                ("highMidQ", 0.5, 4.0),
                ("highShelfHz", 5000.0, 12_000.0),
                ("highShelfGainDb", -6.0, 6.0),
                ("highShelfQ", 0.5, 2.0),
            ],
        ),
        row(
            "compressor",
            json!({ "thresholdDb": -12 }),
            &[
                ("thresholdDb", -30.0, -15.0),
                ("ratio", 2.0, 8.0),
                ("kneeDb", 0.0, 30.0),
                ("attackSeconds", 0.001, 0.05),
                ("releaseSeconds", 0.02, 0.1),
                ("makeUpDb", 0.0, 6.0),
                ("mix", 0.3, 1.0),
                ("sidechainLowCutHz", 20.0, 1000.0),
            ],
        ),
        row(
            "limiter",
            json!({ "gainDb": 12 }),
            &[
                ("gainDb", 0.0, 12.0),
                ("ceilingDb", -12.0, -3.0),
                ("releaseSeconds", 0.01, 0.1),
            ],
        ),
        row(
            "duck",
            json!({}),
            &[
                ("depthDb", 3.0, 12.0),
                ("releaseSeconds", 0.05, 0.2),
                ("curve", -1.0, 1.0),
            ],
        ),
        row(
            "duck",
            json!({ "timing": "tempo" }),
            &[("releaseTicks", 120.0, 480.0)],
        ),
    ]
}

fn space_rows() -> Vec<Row> {
    vec![
        row(
            "delay",
            // Everything from before the jump has faded half a second later.
            json!({ "timeTicks": 120, "feedback": 0.2, "mix": 0.5 }),
            &[
                ("timeTicks", 120.0, 50.0),
                ("feedback", 0.0, 0.3),
                ("lowCutHz", 50.0, 1000.0),
                ("highCutHz", 8000.0, 2000.0),
                ("mix", 0.2, 0.8),
            ],
        ),
        row(
            "reverb",
            json!({ "decaySeconds": 0.2, "size": 0.3, "mix": 0.5 }),
            &[
                ("decaySeconds", 0.3, 0.1),
                ("lowCutHz", 20.0, 500.0),
                ("fasterDecayAboveHz", 1000.0, 10_000.0),
                ("fasterDecayBelowHz", 50.0, 1000.0),
                ("width", 0.0, 1.0),
                ("mix", 0.2, 0.8),
            ],
        ),
        row(
            "distortion",
            json!({}),
            &[
                ("driveDb", 0.0, 24.0),
                ("highCutHz", 1000.0, 10_000.0),
                ("gainDb", -12.0, 0.0),
                ("mix", 0.2, 0.8),
            ],
        ),
        row(
            "bitcrusher",
            json!({}),
            &[
                ("bits", 3.0, 8.0),
                ("sampleRateHz", 4000.0, 24_000.0),
                ("mix", 0.2, 0.8),
            ],
        ),
    ]
}

fn movement_rows() -> Vec<Row> {
    // At each of these speeds, a wave has gone up and down a whole number of times when the knob
    // jumps after half a second. It is therefore at the same place as if it never had another
    // speed.
    let (rate, cycle) = (("rateHz", 2.0, 6.0), [("cycleTicks", 960.0, 240.0)]);
    let width = ("width", 0.0, 1.0);
    vec![
        row("chorus", json!({ "timing": "tempo" }), &cycle),
        row(
            "chorus",
            json!({ "rateHz": 2, "mix": 0.5 }),
            &[
                rate,
                width,
                ("delaySeconds", 0.01, 0.03),
                ("depth", 0.1, 0.5),
                ("lowCutHz", 50.0, 1000.0),
                ("mix", 0.2, 0.8),
            ],
        ),
        row("flanger", json!({ "timing": "tempo" }), &cycle),
        row(
            "flanger",
            json!({ "rateHz": 2, "feedback": 0.3 }),
            &[
                rate,
                width,
                ("delaySeconds", 0.002, 0.005),
                ("depth", 0.2, 0.8),
                ("feedback", 0.0, 0.6),
                ("mix", 0.2, 0.8),
            ],
        ),
        row("phaser", json!({ "timing": "tempo" }), &cycle),
        row(
            "phaser",
            json!({ "rateHz": 2 }),
            &[
                rate,
                width,
                ("centerHz", 400.0, 2000.0),
                ("depthOctaves", 0.5, 2.0),
                ("feedback", 0.0, 0.6),
                ("mix", 0.2, 0.8),
            ],
        ),
        row(
            "width",
            json!({}),
            &[("width", 0.0, 2.0), ("bassMonoHz", 50.0, 400.0)],
        ),
    ]
}

/// The settings that let every part of the synth be heard, and what moves it.
fn synth_rows() -> Vec<Row> {
    let settings = json!({
        // With this seed, every note has a chance that is well above 0.
        "seed": 2, "aStart": "same", "aPosition": 0.3, "bStart": "same", "bPosition": 0.3,
        "bLevel": 0.6, "subLevel": 0.4, "noiseLevel": 0.2, "level": 0.7,
        "filterRouting": "parallel", "filter1Type": "lowPass12", "filter1CutoffHz": 2000,
        "filter2Type": "bandPass",
        "sustain": 0.6, "decaySeconds": 0.05, "glideSeconds": 0.05,
        "envelope1ToFilter1Semitones": 36, "envelope2ToLevel": -0.4,
        "lfo1ToSemitones": 5, "lfo2ToPan": 1, "envelope2ToFilter2Semitones": 12,
    });
    // At 0, what is never used is left out, and a note is worked out in another way. No knob that
    // decides this starts there.
    let whole = [
        ("semitones", 0.0, 5.0),
        ("level", 0.3, 0.8),
        ("pan", -0.5, 0.5),
        ("velocityToLevel", 0.0, 1.0),
        ("glideSeconds", 0.0, 0.1),
        ("subLevel", 0.0, 0.8),
        ("subSemitones", -24.0, -5.0),
        ("noiseLevel", 0.0, 0.6),
        ("noiseColor", -1.0, 1.0),
        ("fmAmount", 0.05, 0.3),
        ("ringAmount", 0.1, 0.8),
    ];
    let oscillator = [
        ("Position", 0.2, 0.9),
        ("Level", 0.2, 0.9),
        ("Semitones", 0.0, 7.0),
        ("Pan", -1.0, 1.0),
        ("Phase", 0.0, 0.5),
    ];
    let voices = [("DetuneCents", 0.0, 60.0), ("Width", 0.0, 1.0)];
    let filter = [
        ("CutoffHz", 400.0, 3000.0),
        ("Resonance", 0.5, 4.0),
        ("DriveDb", 1.0, 24.0),
    ];
    let envelope = [
        ("AttackSeconds", 0.001, 0.04),
        ("HoldSeconds", 0.0, 0.04),
        ("DecaySeconds", 0.01, 0.1),
        ("ReleaseSeconds", 0.01, 0.1),
        ("Sustain", 0.2, 0.8),
        ("Curve", -1.0, 1.0),
    ];
    let lfo = [
        ("RateHz", 5.0, 15.0),
        ("Phase", 0.0, 0.5),
        ("DelaySeconds", 0.0, 0.05),
        ("FadeSeconds", 0.0, 0.1),
    ];

    let vowels = set(&settings, "filter1Type", "vowel");
    let (to_vowels, others): (Vec<_>, Vec<_>) = routes()
        .into_iter()
        .partition(|(route, _, _)| route.ends_with("Vowel"));
    let many = with(&settings, &json!({ "aUnison": 2, "bUnison": 2 }));
    let (to_voices, to_others) = others
        .into_iter()
        .partition(|(route, _, _)| route.ends_with("Cents"));
    let mut rows = vec![
        row("synth", settings.clone(), &whole),
        ("synth", settings.clone(), to_others),
        ("synth", many, to_voices),
        ("synth", vowels.clone(), to_vowels),
        row("synth", vowels, &[("filter1Vowel", 0.0, 0.5)]),
    ];
    let mut add = |part: &str, setting: &str, value: Value, knobs: &[(&str, f64, f64)]| {
        let settings = set(&settings, setting, value);
        rows.push(("synth", settings, knobs_of(part, knobs)));
    };
    for part in ["a", "b"] {
        add(part, "level", json!(0.7), &oscillator);
        add(part, &format!("{part}Unison"), json!(2), &voices);
    }
    for part in ["filter1", "filter2"] {
        add(part, "level", json!(0.7), &filter);
    }
    // The voice has to last until a free envelope has faded.
    for part in ["", "envelope1", "envelope2"] {
        add(part, "releaseSeconds", json!(0.1), &envelope);
    }
    for part in ["lfo1", "lfo2"] {
        let timing = format!("{part}Timing");
        add(part, &timing, json!("hertz"), &lfo);
        add(
            part,
            &timing,
            json!("tempo"),
            &[("CycleTicks", 100.0, 400.0)],
        );
    }
    rows
}

/// The knobs of a part, whose names start with that of the part. The envelope of the level has
/// none.
fn knobs_of(part: &str, knobs: &[(&str, f64, f64)]) -> Vec<Knob> {
    let named = knobs.iter().map(|&(knob, from, to)| {
        let (first, rest) = knob.split_at(1);
        let name = if part.is_empty() {
            first.to_lowercase() + rest
        } else {
            format!("{part}{knob}")
        };
        (name, from, to)
    });
    named.collect()
}

/// The settings that let something move a dial of the synth.
fn routes() -> Vec<Knob> {
    let dials = [
        ("Semitones", 5.0),
        ("Level", 0.3),
        ("Pan", 0.6),
        ("SubLevel", 0.5),
        ("NoiseLevel", 0.5),
        ("FmAmount", 0.3),
        ("APosition", 0.5),
        ("ALevel", -0.5),
        ("ASemitones", 5.0),
        ("ADetuneCents", 50.0),
        ("BPosition", 0.5),
        ("BLevel", 0.4),
        ("BSemitones", 5.0),
        ("BDetuneCents", 50.0),
        ("Filter1Semitones", 24.0),
        ("Filter1Resonance", 5.0),
        ("Filter1Vowel", 0.5),
        ("Filter2Semitones", 24.0),
        ("Filter2Resonance", 5.0),
    ];
    let sources = [
        "velocity",
        "key",
        "chance",
        "envelope1",
        "envelope2",
        "lfo1",
        "lfo2",
    ];
    let routes = sources.iter().flat_map(|source| {
        dials.map(|(dial, amount)| {
            // At 0, oscillator b does nothing to a, and a note is worked out in another way.
            let from = if dial == "FmAmount" { 0.03 } else { 0.0 };
            (format!("{source}To{dial}"), from, amount)
        })
    });
    let is_there = |(route, _, _): &Knob| {
        let (source, dial) = route.split_once("To").expect("it is a route");
        match source {
            // How the velocity moves the level is a setting of its own.
            "velocity" => !["Level", "Pan"].contains(&dial) && !is_tuning(dial),
            "key" | "chance" => {
                let others = ["SubLevel", "NoiseLevel", "Filter1Vowel"];
                !others.contains(&dial) && !dial.ends_with("Cents") && !dial.ends_with("Resonance")
            }
            _ => true,
        }
    };
    routes.filter(is_there).collect()
}

/// Whether a dial of the synth is a pitch.
fn is_tuning(dial: &str) -> bool {
    dial.ends_with("Cents") || ["Semitones", "ASemitones", "BSemitones"].contains(&dial)
}

fn sampler_rows() -> Vec<Row> {
    let settings = json!({
        "recording": "noise", "stops": "withNote", "sustain": 0.6, "decaySeconds": 0.05,
        "endSeconds": 0.5, "cutoffHz": 5000,
    });
    let looped = json!({
        "recording": "noise", "loop": "forward", "loopStartSeconds": 0.02,
        "loopEndSeconds": 0.05, "loopCrossfadeSeconds": 0.01,
    });
    vec![
        row(
            "sampler",
            settings,
            &[
                ("rootPitch", 60.0, 65.0),
                ("semitones", 0.0, 5.0),
                ("startSeconds", 0.0, 0.1),
                ("endSeconds", 0.05, 0.5),
                ("glideSeconds", 0.0, 0.1),
                ("attackSeconds", 0.0, 0.05),
                ("holdSeconds", 0.0, 0.05),
                ("decaySeconds", 0.01, 0.1),
                ("sustain", 0.2, 0.8),
                ("releaseSeconds", 0.01, 0.1),
                ("curve", -1.0, 1.0),
                ("velocityToLevel", 0.0, 1.0),
                ("cutoffHz", 500.0, 5000.0),
                ("resonance", 0.5, 5.0),
            ],
        ),
        row(
            "sampler",
            looped,
            &[
                ("loopStartSeconds", 0.02, 0.04),
                ("loopEndSeconds", 0.05, 0.08),
                ("loopCrossfadeSeconds", 0.0, 0.02),
            ],
        ),
    ]
}

fn struck_rows() -> Vec<Row> {
    let settings = json!({ "variation": 0.5, "decaySeconds": 0.2 });
    let snare = json!({ "variation": 0.5, "snapDecaySeconds": 0.2 });
    let (drive, variation) = (("driveDb", 0.0, 20.0), ("variation", 0.0, 1.0));
    let click = [("clickLevel", 0.0, 1.0), ("clickHz", 1000.0, 8000.0)];
    vec![
        row("kick", settings.clone(), &click),
        row(
            "kick",
            settings.clone(),
            &[
                ("dropSemitones", 12.0, 40.0),
                ("dropSeconds", 0.05, 0.2),
                ("dropCurve", 0.0, 1.0),
                ("decaySeconds", 0.05, 0.2),
                ("decayCurve", 0.0, 1.0),
                ("glideSeconds", 0.0, 0.1),
                ("highCutHz", 200.0, 20_000.0),
                drive,
                variation,
            ],
        ),
        row("tom", settings.clone(), &click),
        row(
            "tom",
            settings.clone(),
            &[
                ("dropSemitones", 0.0, 12.0),
                ("dropSeconds", 0.05, 0.3),
                ("decaySeconds", 0.05, 0.2),
                ("overtones", 0.0, 1.0),
                drive,
                variation,
            ],
        ),
        row("rim", settings.clone(), &click),
        row(
            "rim",
            settings,
            &[
                ("tuneHz", 800.0, 2500.0),
                ("shellHz", 250.0, 600.0),
                ("shellLevel", 0.0, 1.0),
                ("decaySeconds", 0.02, 0.2),
                drive,
                variation,
            ],
        ),
        row(
            "snare",
            snare,
            &[
                ("tuneHz", 150.0, 300.0),
                ("dropSemitones", 0.0, 24.0),
                ("bodyLevel", 0.0, 1.0),
                ("bodyDecaySeconds", 0.05, 0.2),
                ("snapLevel", 0.0, 1.0),
                ("snapDecaySeconds", 0.05, 0.2),
                ("snapHz", 1500.0, 9000.0),
                drive,
                variation,
            ],
        ),
        row(
            "clap",
            json!({ "variation": 0.5, "decaySeconds": 0.15 }),
            &[
                ("hands", 1.0, 5.0),
                ("spreadSeconds", 0.005, 0.02),
                ("decaySeconds", 0.05, 0.2),
                ("toneHz", 800.0, 3000.0),
                ("q", 0.5, 4.0),
                ("width", 0.0, 1.0),
                drive,
                variation,
            ],
        ),
    ]
}

fn metal_rows() -> Vec<Row> {
    let (drive, variation) = (("driveDb", 0.0, 20.0), ("variation", 0.0, 1.0));
    let shimmer = [
        ("tuneHz", 150.0, 500.0),
        ("noise", 0.0, 1.0),
        ("lowCutHz", 3000.0, 9000.0),
        drive,
        variation,
    ];
    let cymbal = json!({ "variation": 0.5, "bellLevel": 0.5, "decaySeconds": 0.2 });
    let hat = json!({ "variation": 0.5, "openTicks": 300 });
    vec![
        row("hat", hat.clone(), &shimmer),
        row(
            "hat",
            hat.clone(),
            &[
                ("closedDecaySeconds", 0.05, 0.2),
                ("openTicks", 100.0, 300.0),
            ],
        ),
        // The notes here are long enough for this.
        row(
            "hat",
            set(&hat, "openTicks", 100),
            &[("openDecaySeconds", 0.05, 0.2)],
        ),
        row("cymbal", cymbal.clone(), &shimmer),
        row(
            "cymbal",
            cymbal,
            &[
                ("decaySeconds", 0.05, 0.2),
                ("strikeLevel", 0.0, 1.0),
                ("bellLevel", 0.0, 1.0),
                ("bellHz", 2000.0, 5000.0),
                ("width", 0.0, 1.0),
            ],
        ),
        row(
            "cowbell",
            json!({ "variation": 0.5, "decaySeconds": 0.2 }),
            &[
                ("tuneHz", 300.0, 700.0),
                ("toneHz", 600.0, 2000.0),
                ("strikeLevel", 0.0, 1.0),
                ("decaySeconds", 0.05, 0.2),
                drive,
                variation,
            ],
        ),
        row(
            "shaker",
            json!({ "variation": 0.5, "jingles": 0.3 }),
            &[
                ("toneHz", 3000.0, 10_000.0),
                ("beadsPerSecond", 200.0, 5000.0),
                ("swellSeconds", 0.0, 0.1),
                ("decaySeconds", 0.05, 0.2),
                ("jingles", 0.0, 1.0),
                ("width", 0.0, 1.0),
                drive,
                variation,
            ],
        ),
    ]
}

/// All knobs that can move, each with the name of its sound and its usual value.
fn moving(sound: &Description) -> Vec<(String, String, f64)> {
    let settings = sound.settings.iter();
    let moving = settings.filter_map(|setting| match setting.values {
        Values::Number { usual, moves, .. } if moves != Moves::Never => {
            Some((sound.name.clone(), setting.name.clone(), usual))
        }
        _ => None,
    });
    moving.collect()
}

/// Who knows a knob of one sound expects it to move in the same way in all others.
#[test]
fn moves_every_frequency_and_sharpness_by_ratio() {
    let library = moonliner_sounds::library();
    let mut found = 0;
    for sound in [library.describe_instruments(), library.describe_effects()].concat() {
        for setting in sound.settings {
            let name = &setting.name;
            let is_one = ["Hz", "Q", "q", "esonance"]
                .iter()
                .any(|end| name.ends_with(end));
            // How far an envelope moves a knob is a distance.
            if let Values::Number { moves, .. } = setting.values
                && is_one
                && !name.contains("To")
            {
                assert_eq!(moves, Moves::ByRatio, "{name} of {}", sound.name);
                found += 1;
            }
        }
    }
    assert!(found > 20);
}

/// Plays a sound with a knob that stays at its first value, one that stays at its second, and one
/// that jumps from the first to the second. The jumping one has to sound like the first in one part
/// of the song, and like the second in another.
fn assert_moves(
    rows: Vec<Row>,
    descriptions: &[Description],
    jump_at: u32,
    [before, after]: [Range<usize>; 2],
    play: impl Fn(&str, &Value) -> Vec<Frame>,
) {
    let moving: Vec<_> = descriptions.iter().flat_map(moving).collect();
    let mut forgotten = moving.clone();
    for (name, settings, knobs) in rows {
        // The settings sound the same with any knob that is at its usual value.
        let plain = OnceCell::new();
        for (knob, from, to) in knobs {
            let is_this =
                |(sound, other, _): &(String, String, f64)| sound == name && *other == knob;
            forgotten.retain(|knob| !is_this(knob));
            let usual = moving.iter().find(|knob| is_this(knob));
            let is_plain =
                settings.get(&knob).is_none() && usual.is_some_and(|(_, _, usual)| *usual == from);
            let play = |value: Value| {
                let mut audio = play(name, &set(&settings, &knob, value));
                audio.resize(after.end, [0.0; 2]);
                audio
            };
            let own = OnceCell::new();
            let first = if is_plain { &plain } else { &own };
            let first = first.get_or_init(|| play(json!(from)));
            let last = play(json!(to));
            let jumping = play(jump(from, jump_at, to));
            for (still, other, part) in [(first, &last, &before), (&last, first, &after)] {
                let wrong = difference(&jumping[part.clone()], &still[part.clone()]);
                assert!(wrong < 1e-3, "{knob} of {name} is off by {wrong}");
                let heard = difference(&other[part.clone()], &still[part.clone()]);
                assert!(heard > 0.01, "{knob} of {name} only changes {heard}");
            }
        }
    }
    assert!(forgotten.is_empty(), "{forgotten:?} never move");
}

/// Plays a sound through an effect whose knob jumps after half a second, for long enough to settle.
/// The ducker hears a kick.
fn play_effect(name: &str, settings: &Value, input: Vec<[f32; 2]>) -> Vec<Frame> {
    let mut effect = json!({ "name": name, "settings": settings });
    let mut song = json!({ "length": 2400 });
    if name == "duck" {
        effect["sidechain"] = json!("kick");
        song["tracks"] = json!([silent_kick()]);
    }
    play_through_in(&song, &json!([effect]), input)
}

/// An effect that looks ahead can hear the jump a little early, and half a second later it has
/// settled.
#[test]
fn moves_every_knob_of_every_effect() {
    // Noise that is loud and quiet in turn, for 50 ms each, and not the same on both sides.
    let level = |i: usize| {
        if (i / 2400).is_multiple_of(2) {
            0.5
        } else {
            0.05
        }
    };
    let frames = noise().zip(noise().skip(1000)).take(2400 * 25).enumerate();
    let input = frames.map(|(i, ([left, _], [right, _]))| [left * level(i), right * level(i)]);
    let input: Vec<_> = input.collect();
    assert_moves(
        [tone_rows(), space_rows(), movement_rows()].concat(),
        &moonliner_sounds::library().describe_effects(),
        960,
        [0..940 * 25, 1920 * 25..2400 * 25],
        |name, settings| play_effect(name, settings, input.clone()),
    );
}

/// Knobs that are meant to be heard when they jump: the bitcrusher is made of steps, a time or a
/// width that changes moves the sound on a tape, and a limiter must never be late for its ceiling.
const HEARD: [(&str, &str); 10] = [
    ("limiter", "ceilingDb"),
    ("delay", "timeTicks"),
    ("bitcrusher", "bits"),
    ("bitcrusher", "sampleRateHz"),
    ("chorus", "delaySeconds"),
    ("chorus", "depth"),
    ("chorus", "width"),
    ("flanger", "delaySeconds"),
    ("flanger", "depth"),
    ("flanger", "width"),
];

/// The corners of a tone of 100 Hz are smaller than 0.0002 of its level, and a jump by half of the
/// level has one of 0.5.
#[test]
fn never_clicks_when_a_knob_of_an_effect_jumps() {
    let rows = [tone_rows(), space_rows(), movement_rows()].concat();
    for (name, settings, knobs) in rows {
        for (knob, from, to) in knobs {
            if HEARD.contains(&(name, &knob)) {
                continue;
            }
            for (from, to) in [(from, to), (to, from)] {
                let settings = set(&settings, &knob, jump(from, 961, to));
                let audio = play_effect(name, &settings, sine_at(100.0, 0.5));
                let (before, after) = audio[..2400 * 25].split_at(961 * 25);
                let still = |part: &[Frame]| (peak(part), sharpness(part));
                let (before, settled) = (still(&before[QUARTER / 2..]), still(&after[QUARTER..]));
                let click = sharpness(&after[..QUARTER]) - before.1.max(settled.1);
                let click = click / before.0.max(settled.0).max(0.5);
                assert!(click < 0.02, "{click} from {knob} of {name} at {to}");
            }
        }
    }
}

#[test]
fn moves_every_knob_of_the_synth() {
    assert_moves_between_notes(synth_rows());
}

#[test]
fn moves_every_knob_of_the_sampler() {
    assert_moves_between_notes(sampler_rows());
}

#[test]
fn moves_every_knob_of_every_drum() {
    assert_moves_between_notes([struck_rows(), metal_rows()].concat());
}

/// Lets each knob of some instruments jump between two notes, once the first has faded.
fn assert_moves_between_notes(rows: Vec<Row>) {
    let recording: Vec<_> = noise().take(QUARTER).collect();
    let recordings = Recordings::from([("noise".to_owned(), recording.into())]);
    let library = moonliner_sounds::library();
    let mut descriptions = library.describe_instruments();
    descriptions.retain(|instrument| rows.iter().any(|(name, ..)| *name == instrument.name));
    assert_moves(
        rows,
        &descriptions,
        400,
        [0..400 * 25, 420 * 25..700 * 25],
        |name, settings| {
            // The second note slides in from the first, if there is a glide.
            let mut notes = [(0, 60.0), (30, 65.0), (420, 60.0), (450, 65.0)]
                .map(|(at, pitch)| note(at, 120, pitch));
            for soft in [1, 3] {
                notes[soft]["velocity"] = json!(0.7);
            }
            render_song(&library, &solo(name, settings, &notes), &recordings)
        },
    );
}

/// The knob of a drum jumps 5 ms after a hit, when even the click is still heard. It then
/// changes the drum, unless its text says that each hit keeps the value.
#[test]
fn moves_the_knobs_of_a_drum_that_rings() {
    let descriptions = moonliner_sounds::library().describe_instruments();
    // A drum is worked out a little ahead of time.
    for (name, settings, knobs) in [struck_rows(), metal_rows()].concat() {
        let drum = descriptions.iter().find(|drum| drum.name == name);
        let drum = drum.expect("the library has the drum");
        let long = match name {
            "hat" => json!({ "openTicks": 1, "openDecaySeconds": 1 }),
            "snare" => json!({ "bodyDecaySeconds": 1, "snapDecaySeconds": 1 }),
            _ => json!({ "decaySeconds": 1 }),
        };
        let settings = with(&settings, &long);
        for (knob, from, to) in knobs {
            // There is no other note to slide in from.
            if knob == "glideSeconds" {
                continue;
            }
            let about = drum.settings.iter().find(|setting| setting.name == knob);
            let is_kept = about.is_some_and(|setting| setting.about.contains("Each hit keeps"));
            let play = |value: Value| {
                play_start(
                    2400,
                    name,
                    &set(&settings, &knob, value),
                    &[note(0, 480, 60.0)],
                )
            };
            let (still, jumping) = (play(json!(from)), play(jump(from, 10, to)));
            assert!(
                difference(&still[..230], &jumping[..230]) < 1e-9,
                "{knob} of {name}"
            );
            let change = difference(&still[230..], &jumping[230..]);
            if is_kept {
                assert!(change == 0.0, "{knob} of {name} changes {change}");
            } else {
                assert!(change > 0.005, "{knob} of {name} only changes {change}");
            }
        }
    }
}
