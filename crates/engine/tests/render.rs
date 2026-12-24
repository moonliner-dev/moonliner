//! What a rendered score sounds like, measured from the audio alone.

use moonliner_engine::{Frame, SAMPLE_RATE, render};
use moonliner_score::{Note, Score, ValidScore};

/// A fixture with a tempo change from 120 to 90 at tick 7680, which is 4 seconds in.
fn changes() -> Score {
    serde_json::from_str(include_str!("../../score/tests/fixtures/changes.json"))
        .expect("the fixture has the shape of a score")
}

/// The fixture with only one track, and one note in it.
fn one_note(note: Note) -> Score {
    let mut score = changes();
    score.tracks.truncate(1);
    score.tracks[0].gain_db = 0.0;
    score.tracks[0].pan = 0.0;
    score.tracks[0].notes = vec![note];
    score
}

const A: Note = Note {
    at: 960,
    length: 1920,
    pitch: 69.0,
    velocity: 0.8,
};

fn play(score: Score) -> Vec<Frame> {
    render(&ValidScore::try_from(score).expect("the score is valid"))
}

/// The highest level that either speaker reaches.
fn peak(audio: &[Frame]) -> [f32; 2] {
    audio.iter().fold([0.0, 0.0], |peak, frame| {
        [peak[0].max(frame[0].abs()), peak[1].max(frame[1].abs())]
    })
}

fn is_silent(audio: &[Frame]) -> bool {
    audio.iter().flatten().all(|&sample| sample == 0.0)
}

fn assert_near(actual: f32, expected: f32) {
    assert!(
        (actual - expected).abs() < 0.001,
        "expected {expected}, got {actual}"
    );
}

#[test]
fn starts_and_ends_a_note_on_the_right_sample() {
    // The note starts after the tempo change, so both tempos count.
    let audio = play(one_note(Note { at: 8640, ..A }));
    let start = 224_000; // 4 seconds at 120, and one beat at 90
    let end = start + 64_000 + 2_400; // two beats at 90, and the fade
    assert!(is_silent(&audio[..=start]));
    assert!(audio[start + 1][0] > 0.0, "the wave starts by going up");
    assert!(!is_silent(&audio[end - 480..end]), "fades until the end");
    assert!(is_silent(&audio[end..]));
}

#[test]
fn plays_the_right_pitch() {
    for (pitch, hertz) in [(69.0, 440), (57.0, 220), (69.5, 453)] {
        let audio = play(one_note(Note { pitch, ..A }));
        // The note is held for one second, from half a second in.
        let second = &audio[24_000..24_000 + SAMPLE_RATE as usize];
        let rises = second
            .windows(2)
            .filter(|w| w[0][0] < 0.0 && w[1][0] >= 0.0);
        let counted = rises.count();
        assert!(counted.abs_diff(hertz) <= 1, "{pitch}: {counted} Hz");
    }
}

#[test]
fn follows_gain_and_velocity() {
    let level = |gain_db, velocity| {
        let mut score = one_note(Note { velocity, ..A });
        score.tracks[0].gain_db = gain_db;
        peak(&play(score))[0]
    };
    let full = level(0.0, 1.0);
    assert_near(level(-20.0, 1.0), full / 10.0);
    assert_near(level(0.0, 0.5), full / 4.0);
}

#[test]
fn keeps_the_same_power_as_a_sound_moves() {
    let at = |pan| {
        let mut score = one_note(Note { velocity: 1.0, ..A });
        score.tracks[0].pan = pan;
        peak(&play(score))
    };
    let [left, right] = at(-1.0);
    assert_near(left, 1.0);
    assert_near(right, 0.0);
    for pan in [-0.5, 0.0, 0.7, 1.0] {
        let [left, right] = at(pan);
        assert_near(left.hypot(right), 1.0);
        assert!(pan == 0.0 || (right > left) == (pan > 0.0), "at {pan}");
    }
}

#[test]
fn rises_and_fades_without_a_click() {
    // Panned hard left, so that the left speaker has the whole level. The note is let go
    // in the middle of a wave, where a sudden stop would be easy to hear.
    let hertz = 475.0;
    let mut score = one_note(Note {
        pitch: 69.0 + 12.0 * (hertz / 440.0_f64).log2(),
        velocity: 1.0,
        ..A
    });
    score.tracks[0].pan = -1.0;
    let audio = play(score);

    // The loudest sample in the 5 ms before a time, which holds more than one wave.
    let level = |ms: usize| peak(&audio[(ms - 5) * 48..ms * 48])[0];
    let (start, end) = (500, 1500);
    assert!(level(start + 10) > 0.99, "is at full level after 5 ms");
    assert!(level(end) > 0.99, "is held until the end");
    assert!((0.4..0.6).contains(&level(end + 27)), "is half faded");

    // A click is a jump that is larger than any step in the wave itself.
    let steepest = 2.0 * std::f64::consts::PI * hertz / f64::from(SAMPLE_RATE);
    for pair in audio.windows(2) {
        assert!(f64::from((pair[1][0] - pair[0][0]).abs()) < steepest * 1.01);
    }
}

#[test]
fn leaves_room_for_the_last_note_to_fade() {
    // The song ends on half a sample, so the smallest rounding error moves the last note
    // past the end of the audio.
    let mut score = one_note(Note {
        at: 1940,
        length: 9385,
        ..A
    });
    score.length = 1940 + 9385;
    score.tempo.truncate(1);
    score.tempo[0].bpm = 144.0;
    score.meter.truncate(1);
    score.sections.truncate(1);

    let audio = play(score);
    let seconds = 11_325.0 / 960.0 * 60.0 / 144.0 + 0.05;
    let samples = f64::from(u32::try_from(audio.len()).unwrap());
    assert!((samples - seconds * f64::from(SAMPLE_RATE)).abs() < 1.0);
    assert!(!is_silent(&audio[audio.len() - 480..]));
}

#[test]
fn adds_tracks_together() {
    let mut both = changes();
    both.tracks[1].notes = vec![A];
    let alone = |track: usize| {
        let mut score = both.clone();
        score.tracks = vec![both.tracks[track].clone()];
        play(score)
    };
    let sum = alone(0).into_iter().zip(alone(1));
    for (frame, (first, second)) in play(both.clone()).iter().zip(sum) {
        assert_near(frame[0], first[0] + second[0]);
        assert_near(frame[1], first[1] + second[1]);
    }
}

/// Continuous integration runs this on Linux, macOS and Windows, and on both Intel and
/// ARM processors. The number may only change together with a change to the sound that is
/// intended and that another test covers.
#[test]
fn gives_the_same_audio_on_every_computer() {
    let bytes = play(changes())
        .into_iter()
        .flatten()
        .flat_map(|sample| sample.to_bits().to_le_bytes());
    // FNV-1a, a checksum that is short enough to write here.
    let checksum = bytes.fold(0xcbf2_9ce4_8422_2325, |hash: u64, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    });
    assert_eq!(checksum, 0x0294_9103_854f_baab);
}
