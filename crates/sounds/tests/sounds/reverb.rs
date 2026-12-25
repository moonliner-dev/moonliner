//! The reverb.

use std::f64::consts::TAU;

use moonliner_engine::Frame;
use serde_json::{Value, json};

use crate::{
    measure::{amount, assert_is_gone, assert_rings_out, is_silent, peak, start},
    studio::{SONG, jump, play_through, sine, with},
};

/// A room in which highs and lows last as long as the rest, without the sound that goes in.
fn room(settings: &Value) -> Value {
    let open = json!({
        "mix": 1, "preDelaySeconds": 0, "lowCutHz": 20,
        "fasterDecayAboveHz": 20_000, "fasterDecayBelowHz": 20,
    });
    json!([{ "name": "reverb", "settings": with(&open, settings) }])
}

/// The answer of a room to a click in both speakers.
fn answer(settings: &Value) -> Vec<Frame> {
    play_through(&room(settings), vec![[1.0; 2]])
}

/// The power of all frames together.
fn energy(audio: &[Frame]) -> f64 {
    audio.iter().flatten().map(|sample| sample * sample).sum()
}

/// How long audio takes to get 60 dB quieter, and by how many decibels it is ever off from
/// fading evenly.
///
/// This is measured as in ISO 3382: with the straight line that is closest to Schroeder's
/// curve, which is the power that is still to come, from 5 to 35 dB below its start.
fn fade(audio: &[Frame]) -> (f64, f64) {
    let mut left = energy(audio);
    let all = left;
    let mut curve = Vec::new();
    for (frame, now) in audio.iter().zip(0_u32..) {
        let level = 10.0 * libm::log10(left / all);
        if level < -35.0 {
            break;
        }
        if level < -5.0 {
            curve.push((f64::from(now) / 48_000.0, level));
        }
        left -= energy(&[*frame]);
    }
    let sum = |of: &dyn Fn(f64, f64) -> f64| curve.iter().map(|&(x, y)| of(x, y)).sum::<f64>();
    let count = sum(&|_, _| 1.0);
    let (x, y) = (sum(&|x, _| x) / count, sum(&|_, y| y) / count);
    let slope = sum(&|now, level| (now - x) * (level - y)) / sum(&|now, _| (now - x) * (now - x));
    let off = |&(now, level): &(f64, f64)| (level - y - slope * (now - x)).abs();
    (-60.0 / slope, curve.iter().map(off).fold(0.0, f64::max))
}

#[test]
fn fades_evenly_in_the_time_of_the_decay() {
    // A pulse of a millisecond has little in it above 2000 Hz, where damping starts to count.
    #[expect(clippy::cast_possible_truncation, reason = "recordings are 32-bit")]
    let rise = |now: u32| (1.0 - libm::cos(TAU * f64::from(now) / 48.0)) as f32;
    let pulse: Vec<_> = (0..48).map(|now| [rise(now); 2]).collect();
    for (decay, size) in [(0.4, 0.3), (2.0, 1.0)] {
        let settings = json!({ "decaySeconds": decay, "size": size });
        let audio = play_through(&room(&settings), pulse.clone());
        let (seconds, off) = fade(&audio);
        // Nobody hears a difference of 5 percent.
        assert!(
            (seconds / decay - 1.0).abs() < 0.05,
            "{seconds} s, not {decay} s"
        );
        assert!(off < 1.5, "is {off} dB off after a decay of {decay} s");
        // The pulse comes out as loud as it was, give or take 3 dB. Its own power is the sum
        // of (1 - cos)^2, which is 1.5 on average.
        let loudness = energy(&audio) / (2.0 * 48.0 * 1.5);
        assert!((0.5..2.0).contains(&loudness), "{loudness} after {decay} s");
    }
}

/// How long tones around a frequency take to get 60 dB quieter once they stop.
fn fade_at(hertz: f64) -> f64 {
    let settings = json!({
        "decaySeconds": 1.5, "fasterDecayAboveHz": 4000, "fasterDecayBelowHz": 250
    });
    let tones = (0..24_000_u32).map(|now| {
        let tone = |i: u32| {
            let hertz = hertz * (0.9 + 0.02 * f64::from(i));
            libm::sin(TAU * hertz * f64::from(now) / 48_000.0 + f64::from(i * i))
        };
        #[expect(clippy::cast_possible_truncation, reason = "recordings are 32-bit")]
        let sample = (0..=10).map(tone).sum::<f64>() as f32;
        [sample; 2]
    });
    fade(&play_through(&room(&settings), tones.collect())[24_000..]).0
}

#[test]
fn fades_twice_as_fast_where_it_says() {
    for (hertz, expected) in [(1000.0, 1.5 / 1.125), (4000.0, 0.75), (250.0, 0.75)] {
        let seconds = fade_at(hertz);
        assert!(
            (seconds / expected - 1.0).abs() < 0.1,
            "{seconds} s at {hertz} Hz"
        );
    }
}

/// Echoes that are too many to hear one by one are spread like noise, in which 31.7 percent
/// of the samples are further from 0 than the average. This is known as the normalised echo
/// density of J. S. Abel and P. Huang.
#[test]
fn soon_has_too_many_echoes_to_hear_one_by_one() {
    let audio = answer(&json!({}));
    for (ms, expected) in [(50, 0.75), (80, 0.85), (150, 0.9), (300, 0.9)] {
        let window = &audio[(ms - 10) * 48..(ms + 10) * 48];
        let average = (energy(window) / 1920.0).sqrt();
        let samples = window.iter().flatten();
        let far = samples.filter(|sample| sample.abs() > average).count();
        let density = f64::from(u32::try_from(far).unwrap()) / 1920.0 / 0.3173;
        assert!(density > expected, "{density} after {ms} ms");
    }
}

/// The power of noise goes up and down from one frequency to the next, and the average of
/// its square is twice the square of its average. Tones that ring stand out by more.
#[test]
fn has_no_tones_that_ring() {
    let mut late = answer(&json!({ "decaySeconds": 4 }))[24_000..72_000].to_vec();
    for (frame, now) in late.iter_mut().zip(0_u32..) {
        let way = f64::from(now) / 48_000.0;
        // Undoes the fade, and fades in and out so that one frequency doesn't blur the next.
        let level = libm::pow(1000.0, way / 4.0) * (1.0 - libm::cos(TAU * way));
        *frame = frame.map(|sample| sample * level);
    }
    let powers = (0..400_u32).map(|i| amount(&late, f64::from(5000 + i)).map(|x| x * x));
    let powers: Vec<_> = powers.flatten().collect();
    let average = |values: Vec<f64>| values.iter().sum::<f64>() / 800.0;
    let of_squares = average(powers.iter().map(|power| power * power).collect());
    let ratio = of_squares / libm::pow(average(powers), 2.0);
    assert!(ratio < 2.5, "{ratio}");
}

#[test]
fn surrounds_the_listener() {
    let alike = |width: f64| {
        let audio = answer(&json!({ "width": width, "decaySeconds": 0.5 }));
        let both: f64 = audio.iter().map(|[left, right]| left * right).sum();
        both / (energy(&audio) / 2.0)
    };
    assert!(alike(1.0).abs() < 0.05, "{}", alike(1.0));
    // The difference between the speakers has a quarter of its power.
    assert!((alike(0.5) - 0.6).abs() < 0.05, "{}", alike(0.5));
    assert!((alike(0.0) - 1.0).abs() < 1e-9, "{}", alike(0.0));
}

#[test]
fn starts_after_the_pre_delay() {
    let start_with = |pre_delay: f64, size: f64| {
        start(&answer(&json!({
            "preDelaySeconds": pre_delay, "size": size, "decaySeconds": 0.5
        })))
    };
    let first = start_with(0.0, 1.0);
    assert!((48..480).contains(&first), "{first}");
    assert_eq!(start_with(0.1, 1.0), 4800 + first);
    assert!(start_with(0.0, 2.0).abs_diff(2 * first) < 20);
}

#[test]
fn fades_faster_once_the_decay_moves() {
    let audio = answer(&json!({ "decaySeconds": jump(4.0, 960, 0.5) }));
    let power_at = |ms: usize| energy(&audio[ms * 48..(ms + 100) * 48]);
    // This is 4.5 dB, which is a factor of 2.8.
    let quieter = power_at(100) / power_at(400);
    assert!((2.0..4.0).contains(&quieter), "{quieter}");
    let (after, _) = fade(&audio[600 * 48..]);
    assert!((after / 0.5 - 1.0).abs() < 0.1, "{after}");
}

/// What still rings must not be turned up when the room gets smaller.
#[test]
fn never_swells_when_the_decay_drops() {
    let audio = answer(&json!({ "decaySeconds": jump(8.0, 960, 0.3) }));
    let powers: Vec<_> = audio[450 * 48..900 * 48]
        .chunks(50 * 48)
        .map(energy)
        .collect();
    for pair in powers.windows(2) {
        assert!(pair[1] < pair[0] * 1.25, "{powers:?}");
    }
}

#[test]
fn hears_both_speakers() {
    for click in [[1.0, 0.0], [0.0, 1.0], [1.0, -1.0]] {
        let audio = play_through(&room(&json!({ "decaySeconds": 0.5 })), vec![click]);
        let went_in = f64::from(click[0] * click[0] + click[1] * click[1]);
        let loudness = energy(&audio) / went_in;
        assert!((0.4..2.0).contains(&loudness), "{loudness} from {click:?}");
    }
}

/// A kick or a bass would otherwise come back as loud as it went in.
#[test]
fn keeps_the_bass_out_of_the_room() {
    let settings = json!({ "mix": 1 });
    let usual = json!([{ "name": "reverb", "settings": settings }]);
    let level = |hertz: f64| {
        let audio = play_through(&usual, sine(hertz));
        energy(&audio[SONG / 2..SONG]) / 48_000.0
    };
    assert!(
        level(50.0) < level(500.0) / 30.0,
        "{} {}",
        level(50.0),
        level(500.0)
    );
}

#[test]
fn leaves_the_sound_as_it_is_without_a_mix() {
    let audio = play_through(&room(&json!({ "mix": 0 })), vec![[1.0, 0.5]]);
    assert!((audio[0][0] - 1.0).abs() < 1e-9 && (audio[0][1] - 0.5).abs() < 1e-9);
    assert!(is_silent(&audio[1..]));
}

#[test]
fn rings_out_after_the_song() {
    for settings in [
        json!({}),
        json!({ "decaySeconds": 0.5, "size": 0.3, "preDelaySeconds": 0.3 }),
    ] {
        assert_rings_out(&json!({ "name": "reverb", "settings": settings }));
    }
    assert_is_gone(&json!({ "name": "reverb", "settings": { "mix": 1, "decaySeconds": 6 } }));
}

/// Numbers that are almost 0 take very long to work with.
#[test]
fn gets_completely_silent() {
    let audio = answer(&json!({ "decaySeconds": 0.1, "size": 0.3 }));
    assert!(peak(&audio) > 0.1);
    assert!(is_silent(&audio[SONG - 1..]));
}
