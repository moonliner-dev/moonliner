//! The delay.

use std::f64::consts::TAU;

use moonliner_engine::Frame;
use serde_json::{Value, json};

use crate::{
    measure::{amount, assert_is_gone, assert_rings_out, is_silent, peak, start, unsqueezed},
    studio::{QUARTER, SONG, jump, late_click, play_through, play_through_at, sine},
};

/// A delay that lets nothing through but its repeats.
fn repeats(mut settings: Value) -> Value {
    settings["mix"] = json!(1);
    json!([{ "name": "delay", "settings": settings }])
}

/// How many times louder a tone is after some trips through the analogue filters.
fn cut(hertz: f64, low_cut: f64, high_cut: f64, times: usize) -> f64 {
    let above_low = unsqueezed(hertz) / unsqueezed(low_cut);
    let above_high = unsqueezed(hertz) / unsqueezed(high_cut);
    let once = above_low / libm::hypot(1.0, above_low) / libm::hypot(1.0, above_high);
    std::iter::repeat_n(once, times).product()
}

#[test]
fn repeats_on_the_beat_and_loses_highs_and_lows() {
    let settings = json!({
        "timeTicks": 480, "feedback": 0.5, "lowCutHz": 200, "highCutHz": 3000
    });
    let eighth = QUARTER / 2;
    for (side, click) in [[1.0, 0.0], [0.0, 1.0]].into_iter().enumerate() {
        let audio = play_through(&repeats(settings.clone()), vec![click]);
        assert!(peak(&audio[..eighth]) < 1e-9);
        for (repeat, quieter) in (1..).zip([1.0, 0.5, 0.25, 0.125]) {
            let heard = &audio[repeat * eighth - 10..(repeat + 1) * eighth - 10];
            assert_eq!(start(heard), 10, "repeat {repeat}");
            assert!(heard[10][side] > 0.0, "repeat {repeat} is upside down");
            for hertz in [100.0, 1000.0, 5000.0] {
                let expected = quieter * cut(hertz, 200.0, 3000.0, repeat);
                let levels = amount(heard, hertz);
                assert!(
                    (levels[side] - expected).abs() < 1e-4,
                    "expected {expected}, got {levels:?} at {hertz} Hz in repeat {repeat}"
                );
                assert!(levels[1 - side] == 0.0, "repeat {repeat} is on both sides");
            }
        }
    }
}

#[test]
fn throws_repeats_from_side_to_side() {
    let settings = json!({ "timeTicks": 960, "feedback": 0.5, "mode": "pingPong" });
    for click in [[1.0, 0.0], [0.0, 1.0]] {
        let audio = play_through(&repeats(settings.clone()), vec![click]);
        let level = |quarter: usize| {
            let start = quarter * QUARTER;
            amount(&audio[start - 10..start + QUARTER - 10], 1000.0)
        };
        let once = cut(1000.0, 150.0, 6000.0, 1);
        for (quarter, expected) in [
            (1, [0.5 * once, 0.0]),
            (2, [0.0, 0.25 * once * once]),
            (3, [0.125 * once * once * once, 0.0]),
        ] {
            for (level, expected) in level(quarter).iter().zip(expected) {
                assert!((level - expected).abs() < 1e-4, "{level} in {quarter}");
            }
            let first = audio[quarter * QUARTER];
            assert!(first[0] + first[1] > 0.0, "{quarter} is upside down");
        }
    }
}

/// What comes in stays as loud as it is until the repeats are, too.
#[test]
fn adds_the_repeats_to_the_sound() {
    for (mix, dry, wet) in [
        (0.0, 1.0, 0.0),
        (0.2, 1.0, 0.4),
        (0.5, 1.0, 1.0),
        (0.75, 0.5, 1.0),
    ] {
        let settings = json!({ "timeTicks": 960, "mix": mix });
        let effect = json!([{ "name": "delay", "settings": settings }]);
        let mixed = play_through(&effect, vec![[1.0; 2]]);
        let alone = play_through(&repeats(settings), vec![[1.0; 2]]);
        assert!((mixed[0][0] - dry).abs() < 1e-9, "{}", mixed[0][0]);
        for (mixed, alone) in mixed.iter().zip(&alone).skip(1) {
            assert!((mixed[0] - wet * alone[0]).abs() < 1e-9);
        }
    }
}

#[test]
fn plays_between_two_samples() {
    // This is 6007.5 samples, at a pitch that is as far from being smooth as most music gets.
    let settings = json!({
        "timeTicks": 240.3, "feedback": 0, "lowCutHz": 20, "highCutHz": 20_000
    });
    let (hertz, level) = (8000.0, cut(8000.0, 20.0, 20_000.0, 1));
    let audio = play_through(&repeats(settings), sine(hertz));
    // One filter turns the wave back, and the other turns it forward a little.
    let turned = libm::atan2(unsqueezed(20.0), unsqueezed(hertz))
        - libm::atan2(unsqueezed(hertz), unsqueezed(20_000.0));
    for (frame, now) in audio.iter().zip(0_u32..).skip(10_000).take(1000) {
        let turns = hertz * (f64::from(now) - 6007.5) / 48_000.0;
        let expected = level * libm::sin(TAU * turns + turned);
        assert!((frame[0] - expected).abs() < 0.01, "at {now}");
    }
}

#[test]
fn cuts_more_or_less_as_the_knobs_move() {
    let settings = json!({
        "timeTicks": 30,
        "feedback": 0,
        "lowCutHz": jump(20.0, 1920, 2000.0),
        "highCutHz": jump(200.0, 960, 20_000.0),
    });
    let audio = play_through(&repeats(settings), sine(1000.0));
    for (ms, low_cut, high_cut) in [
        (400, 20.0, 200.0),
        (900, 20.0, 20_000.0),
        (1400, 2000.0, 20_000.0),
    ] {
        let level = peak(&audio[ms * 48..][..480]);
        let expected = cut(1000.0, low_cut, high_cut, 1);
        assert!((level - expected).abs() < 0.01, "{level} after {ms} ms");
    }
}

/// However the tempo moves, what is played on one beat is repeated on another.
#[test]
fn stays_on_the_beat_when_the_tempo_moves() {
    // Speeds up from 90 to 180 beats per minute over the song.
    let tempo = json!({ "keys": [{ "at": 0, "value": 90 }, { "at": 3840, "value": 180 }] });
    // The integral of one over the tempo is a logarithm.
    let sample_of = |beat: f64| 4.0 / 90.0 * libm::log(1.0 + beat / 4.0) * 60.0 * 48_000.0;
    let effect = repeats(json!({ "timeTicks": 960, "feedback": 0, "highCutHz": 20_000 }));
    for beat in [0.0, 0.5, 1.7] {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "it is a place in the song"
        )]
        let mut clicks = vec![[0.0; 2]; sample_of(beat) as usize];
        clicks.push([1.0; 2]);
        let audio = play_through_at(&tempo, &effect, clicks);
        let repeated = u32::try_from(start(&audio)).unwrap();
        // The motor needs a moment to follow. Nobody hears that something is 5 ms late.
        let late = f64::from(repeated) - sample_of(beat + 1.0);
        assert!(late.abs() < 240.0, "{late} samples late from beat {beat}");
    }
}

/// Counts how often a wave goes up through 0 in a second, measured over 50 ms.
fn hertz(audio: &[Frame]) -> f64 {
    let rises = audio[..2400]
        .windows(2)
        .filter(|pair| pair[0][0] < 0.0 && pair[1][0] >= 0.0);
    rises.map(|_| 20.0).sum()
}

#[test]
fn glides_in_pitch_like_a_tape_machine() {
    // After half a second, the motor runs at half or at twice its speed.
    for (from, to) in [(240.0, 480.0), (480.0, 240.0)] {
        let time = jump(from, 960, to);
        let settings = json!({ "timeTicks": time, "feedback": 0, "highCutHz": 20_000 });
        let audio = play_through(&repeats(settings), sine(1000.0));
        let changed = 1000.0 * from / to;
        let hertz_at = |ms: usize| hertz(&audio[ms * 48..]);
        for (ms, expected) in [(400, 1000.0), (570, changed), (900, 1000.0)] {
            let hertz = hertz_at(ms);
            assert!((hertz - expected).abs() <= 40.0, "{hertz} Hz at {ms} ms");
        }
        let on_the_way = hertz_at(500);
        assert!(on_the_way > changed.min(1000.0) && on_the_way < changed.max(1000.0));
        // A click is a step that is larger than any in the highest wave.
        let steepest = TAU * changed.max(1000.0) / 48_000.0;
        for pair in audio[SONG / 8 + 1000..SONG - 200].windows(2) {
            assert!((pair[1][0] - pair[0][0]).abs() < steepest * 1.01);
        }
    }
}

#[test]
fn stays_calm_however_wildly_it_is_moved() {
    let keys = (0..480_usize).map(|i| {
        let value = [30, 480, 200, 40][i % 4];
        json!({ "at": 8 * i, "value": value, "ease": "hold" })
    });
    let time = json!({ "keys": keys.collect::<Vec<_>>() });
    let settings = json!({ "timeTicks": time, "feedback": 0.8 });
    let audio = play_through(&repeats(settings), sine(200.0));
    // All repeats of a feedback of 0.8 add up to 5 at the most.
    assert!(peak(&audio) < 5.0);
}

#[test]
fn rings_out_after_the_song() {
    for (feedback, low_cut) in [(0.0, 20), (0.5, 20), (0.8, 150)] {
        let settings = json!({
            "timeTicks": 240, "feedback": feedback, "lowCutHz": low_cut, "mix": 1
        });
        assert_rings_out(&json!({ "name": "delay", "settings": settings }));
    }
}

/// The filters take something off every repeat, so there is less to wait for.
#[test]
fn does_not_leave_a_long_silence() {
    let seconds = |settings: Value| {
        let audio = play_through(&repeats(settings), late_click());
        f64::from(u32::try_from(audio.len() - SONG).unwrap()) / 48_000.0
    };
    // The filters leave at most 1 / (1 + 200 / 2000) each time. After that and the feedback,
    // the 50th repeat is the last that isn't 138 dB quieter than the click.
    let filtered = seconds(json!({
        "timeTicks": 240, "feedback": 0.8, "lowCutHz": 200, "highCutHz": 2000
    }));
    assert!((filtered - 50.0 * 0.125).abs() < 0.02, "{filtered} s");
}

/// It takes more than half a minute until these repeats are gone.
#[test]
fn does_not_end_a_song_that_still_echoes() {
    let settings = json!({
        "timeTicks": 240, "feedback": 0.95, "lowCutHz": 20, "highCutHz": 20_000, "mix": 1
    });
    assert_is_gone(&json!({ "name": "delay", "settings": settings }));
}

/// Numbers that are almost 0 take very long to work with.
#[test]
fn gets_completely_silent() {
    let settings = json!({ "timeTicks": 30, "feedback": 0.1 });
    let audio = play_through(&repeats(settings), vec![[1.0; 2]]);
    assert!(is_silent(&audio[SONG - 1..]));
}
