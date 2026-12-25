//! The ducker.

use moonliner_engine::{Recordings, Renderer};
use moonliner_score::ValidScore;
use serde_json::{Value, json};

use crate::{
    measure::{assert_near, db, real, samples, sharpness},
    studio::{QUARTER, levels, note, play_through_in, set, sine, with},
};

/// A track of a drum kit.
fn drum(name: &str, settings: &Value, notes: &[Value]) -> Value {
    json!({
        "id": name,
        "instrument": { "name": name, "settings": settings },
        "notes": notes,
        "channel": { "output": "kit" },
    })
}

/// The effect with these settings, and a song with a drum kit that only the effect hears.
fn with_kit(settings: &Value, drums: &[Value]) -> (Value, Value) {
    let effects = json!([{ "name": "duck", "sidechain": "kit", "settings": settings }]);
    let kit = json!({ "id": "kit", "channel": { "gainDb": -96 } });
    let song = json!({ "length": 3840, "tracks": drums, "buses": [kit] });
    (song, effects)
}

/// The change in decibels that the effect makes to each sample of a song at this tempo.
fn changes(tempo: f64, settings: &Value, drums: &[Value]) -> Vec<f64> {
    let (song, effects) = with_kit(settings, drums);
    let length = samples(4.0 * 60_000.0 / tempo);
    let input = levels(&[(length, 0.0)]);
    let output = play_through_in(&set(&song, "tempo", tempo), &effects, input);
    output[..length].iter().map(|frame| db(frame[0])).collect()
}

/// A kick on the second beat that is this loud, in decibels, and rings for this many seconds.
fn kick(gain_db: f64, seconds: f64) -> Value {
    let note = with(&note(960, 240, 31.0), &json!({ "gainDb": gain_db }));
    drum("kick", &json!({ "decaySeconds": seconds }), &[note])
}

/// How many milliseconds after the second beat the sound is all the way back.
fn time_back(tempo: f64, settings: &Value, drums: &[Value]) -> f64 {
    let changes = changes(tempo, settings, drums);
    let last = changes.iter().rposition(|change| *change < -0.001);
    real(last.expect("the sound goes down")) / 48.0 - 60_000.0 / tempo
}

#[test]
fn goes_down_by_the_depth_however_loud_the_kick_is() {
    for gain_db in [0.0, -10.0, -20.0, -30.0] {
        for depth in [1.5, 6.0, 24.0] {
            let changes = changes(120.0, &json!({ "depthDb": depth }), &[kick(gain_db, 0.5)]);
            let lowest = changes.iter().copied().fold(0.0, f64::min);
            assert_near(lowest, -depth, 0.01);
        }
    }
}

#[test]
fn is_out_of_the_way_when_the_kick_starts() {
    for gain_db in [0.0, -30.0] {
        let changes = changes(120.0, &json!({}), &[kick(gain_db, 0.5)]);
        // It looks 5 ms ahead.
        assert_near(changes[QUARTER - 240], 0.0, 0.001);
        assert_near(changes[QUARTER], -6.0, 0.5);
    }
}

#[test]
fn comes_back_in_the_given_time() {
    for release in [0.1, 0.4] {
        for (gain_db, seconds) in [(0.0, 0.05), (0.0, 3.0), (-30.0, 0.05), (-30.0, 3.0)] {
            let settings = json!({ "releaseSeconds": release });
            let back = time_back(120.0, &settings, &[kick(gain_db, seconds)]);
            // The start of a hit is found within a millisecond.
            assert_near(back, release * 1000.0, 1.0);
        }
    }
}

#[test]
fn comes_back_with_the_tempo() {
    let settings = json!({ "timing": "tempo", "releaseTicks": 720 });
    for (tempo, ms) in [(120.0, 375.0), (240.0, 187.5)] {
        assert_near(time_back(tempo, &settings, &[kick(0.0, 0.5)]), ms, 1.0);
    }
}

#[test]
fn comes_back_along_the_curve() {
    // The part that is still taken away halfway through. At both ends of the knob, the curve is
    // 30 dB further by then.
    let steep = 1.0 / (1.0 + libm::pow(10.0, 30.0 / 20.0));
    for (curve, left) in [(1.0, steep), (0.0, 0.5), (-1.0, 1.0 - steep)] {
        let settings = json!({ "depthDb": 60, "releaseSeconds": 0.4, "curve": curve });
        let changes = changes(120.0, &settings, &[kick(0.0, 0.5)]);
        let gain = libm::pow(10.0, changes[QUARTER + 9600] / 20.0);
        assert_near(gain, 1.0 - 0.999 * left, 0.01);
    }
}

/// Every moment, in ticks, at which the sound gets down to the depth of 6 dB.
fn hits(tempo: f64, drums: &[Value]) -> Vec<f64> {
    let changes = changes(tempo, &json!({}), drums);
    let mut hits = Vec::new();
    let mut is_down = false;
    for (now, change) in changes.iter().enumerate() {
        if !is_down && *change < -5.99 {
            hits.push(real(now) / 48_000.0 * tempo * 16.0);
            is_down = true;
        } else if *change > -5.9 {
            is_down = false;
        }
    }
    hits
}

/// Checks that these drums turn the sound down at these ticks, and never else.
#[track_caller]
fn assert_hits(tempo: f64, drums: &[Value], expected: &[u32]) {
    let hits = hits(tempo, drums);
    // Six milliseconds. An overdriven 808 hides the start of the next one for up to five.
    let close = 0.006 * tempo * 16.0;
    let pairs = hits.iter().zip(expected);
    let is_right = hits.len() == expected.len()
        && pairs
            .into_iter()
            .all(|(hit, at)| (hit - f64::from(*at)).abs() < close);
    assert!(is_right, "hits at {hits:?}, not at {expected:?}");
}

/// Notes of the same length and pitch at some ticks.
fn notes(at: &[u32], length: u32, pitch: f64) -> Vec<Value> {
    at.iter().map(|at| note(*at, length, pitch)).collect()
}

const BEATS: [u32; 4] = [0, 960, 1920, 2880];

#[test]
fn hears_every_kick_of_a_roll() {
    let roll: Vec<_> = (0..32).map(|i| i * 120).collect();
    for settings in [
        json!({}),
        json!({ "clickLevel": 0 }),
        json!({ "driveDb": 20 }),
    ] {
        assert_hits(
            120.0,
            &[drum("kick", &settings, &notes(&roll, 60, 31.0))],
            &roll,
        );
        assert_hits(
            174.0,
            &[drum("kick", &settings, &notes(&roll, 60, 31.0))],
            &roll,
        );
    }
}

/// An 808 is still loud when the next one starts, and stops suddenly where it has a rest.
#[test]
fn hears_nothing_in_the_tail_of_a_kick() {
    for drive in [0, 12, 24] {
        for pitch in [24.0, 28.0, 33.0] {
            let settings = json!({
                "dropSemitones": 22, "decaySeconds": 3, "decayCurve": 0.2, "driveDb": drive,
                "stops": "withNote",
            });
            let long = drum("kick", &settings, &notes(&BEATS, 960, pitch));
            assert_hits(140.0, &[long], &BEATS);
            let short = drum("kick", &settings, &notes(&BEATS, 600, pitch));
            assert_hits(140.0, &[short], &BEATS);
        }
    }
}

#[test]
fn hears_the_kicks_and_snares_of_a_kit_but_not_its_hats() {
    let sixteenths: Vec<_> = (0..16).map(|i| i * 240).collect();
    let hats = drum("hat", &json!({}), &notes(&sixteenths, 120, 60.0));
    let shaker = drum("shaker", &json!({}), &notes(&sixteenths, 120, 60.0));
    let kick = drum("kick", &json!({}), &notes(&[0, 1200, 1920], 240, 31.0));
    let snare = drum("snare", &json!({}), &notes(&[960, 2880], 240, 60.0));
    let clap = drum("clap", &json!({}), &notes(&[960, 2880], 240, 60.0));
    assert_hits(
        124.0,
        &[hats.clone(), shaker.clone(), kick, snare, clap],
        &[0, 960, 1200, 1920, 2880],
    );
    assert_hits(124.0, &[hats, shaker], &[]);
}

#[test]
fn hears_the_other_drums_and_the_cymbals() {
    for (name, pitch) in [
        ("tom", 45.0),
        ("rim", 60.0),
        ("cowbell", 60.0),
        ("cymbal", 60.0),
    ] {
        let drums = drum(name, &json!({}), &notes(&[960, 2880], 240, pitch));
        assert_hits(120.0, &[drums], &[960, 2880]);
    }
}

#[test]
fn never_clicks() {
    // The next kick comes long before the sound is back.
    let kicks = drum("kick", &json!({}), &notes(&[0, 480, 960, 1200], 240, 31.0));
    let settings = json!({ "depthDb": 24, "releaseSeconds": 0.5 });
    let (song, effects) = with_kit(&settings, &[kicks]);
    let corner = sharpness(&play_through_in(&song, &effects, sine(50.0)));
    // A straight fall in 5 ms would have a corner of 0.004.
    assert!(corner < 0.0005, "{corner}");
}

#[test]
fn is_refused_without_a_sidechain() {
    let song = json!({
        "version": 1, "title": "Nothing to hear", "length": 960, "tempo": 120,
        "meter": [{ "at": 0, "beats": 4, "unit": 4 }],
        "master": { "effects": [{ "name": "duck" }] },
    });
    let score = ValidScore::from_json(&song.to_string()).expect("only the ducker knows");
    let renderer = Renderer::new(&score, &moonliner_sounds::library(), &Recordings::new());
    let error = renderer.err().expect("there is a problem").to_string();
    assert!(
        error.contains("master.effects[0].sidechain: must be"),
        "{error}"
    );
}
