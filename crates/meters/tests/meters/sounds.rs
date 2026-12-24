//! Sounds with known properties.

use std::f64::consts::{PI, TAU};

use moonliner_meters::Note;

/// How the instrument plays.
#[derive(Clone, Copy, Default)]
pub struct Playing {
    /// How sharp it is, in cents.
    pub sharp: f64,
    /// How late it is, in seconds.
    pub late: f64,
    /// How long each note takes to swell to its full level, in seconds.
    pub attack: f64,
    /// How far the pitch wavers to each side, in cents.
    pub vibrato: f64,
}

/// A steady tone from both speakers. Its peaks are at `db` decibels.
pub fn tone(hertz: f64, seconds: f64, db: f64) -> Vec<[f32; 2]> {
    let gain = 10_f64.powf(db / 20.0);
    let mut audio = silence(seconds);
    for (frame, i) in audio.iter_mut().zip(0..) {
        add(frame, (TAU * hertz * f64::from(i) / 48_000.0).sin() * gain);
    }
    audio
}

pub fn silence(seconds: f64) -> Vec<[f32; 2]> {
    vec![[0.0; 2]; samples(seconds)]
}

/// Plays some notes on an instrument with six overtones. Each fades out in 0.05 seconds
/// after it is let go.
pub fn play(notes: &[Note], playing: Playing) -> Vec<[f32; 2]> {
    let end = notes.iter().map(|note| note.end).fold(0.0, f64::max);
    let mut audio = silence(end + 0.5);
    for note in notes {
        add_note(&mut audio, note, playing);
    }
    audio
}

pub fn add_note(audio: &mut [[f32; 2]], note: &Note, playing: Playing) {
    let held = note.end - note.start;
    let frequency = note.frequency * (playing.sharp / 1200.0).exp2();
    let deviation = (playing.vibrato / 1200.0).exp2() - 1.0;
    let mut turns = 0.0;
    for (frame, i) in audio[samples(note.start + playing.late)..]
        .iter_mut()
        .zip(0..)
    {
        let time = f64::from(i) / 48_000.0;
        let fall = ((held + 0.05 - time) / 0.05).min(1.0);
        if fall <= 0.0 {
            break;
        }
        // The slowest part of a swell is at its start, as when a bow sets a string going.
        let rise = 0.5 - 0.5 * (PI * (time / (playing.attack + 0.002)).min(1.0)).cos();
        let wave: f64 = (1..=6)
            .map(|k| (TAU * turns * f64::from(k)).sin() / f64::from(k))
            .sum();
        add(frame, wave * rise * fall * 0.1);
        let waver = (TAU * 5.5 * (note.start + time)).sin();
        turns += frequency * (1.0 + deviation * waver) / 48_000.0;
    }
}

/// Adds noise from both speakers that is the same in every run.
pub fn add_noise(audio: &mut [[f32; 2]], level: f64) {
    let mut state = 1_u32;
    for frame in audio {
        // A linear congruential generator, with the constants of Numerical Recipes.
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        add(
            frame,
            (f64::from(state) / f64::from(u32::MAX) - 0.5) * level,
        );
    }
}

fn add(frame: &mut [f32; 2], sample: f64) {
    #[expect(clippy::cast_possible_truncation, reason = "samples are 32-bit")]
    for side in frame {
        *side += sample as f32;
    }
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the times are short, and never negative"
)]
pub fn samples(seconds: f64) -> usize {
    (seconds * 48_000.0).round() as usize
}

/// A melody of 12 notes. Each is held until the next, for one or two times `length`
/// seconds. It moves around a pitch that is counted in semitones, where 69 is 440 Hz.
pub fn melody(pitch: f64, length: f64) -> Vec<Note> {
    let mut start = 0.5;
    let steps = [0, 4, 2, 7, 5, 12, 9, 2].into_iter().cycle();
    let lengths = [1.0, 1.0, 2.0, 1.0, 1.0].into_iter().cycle();
    steps
        .zip(lengths)
        .take(12)
        .map(|(step, times)| {
            let note = Note {
                start,
                end: start + times * length,
                frequency: 440.0 * ((pitch - 69.0 + f64::from(step)) / 12.0).exp2(),
            };
            start = note.end;
            note
        })
        .collect()
}

/// Every note of a melody as a chord, with these distances in semitones.
pub fn chords(melody: &[Note], semitones: &[f64]) -> Vec<Note> {
    let chord = |note: &Note| {
        let note = *note;
        semitones.iter().map(move |step| Note {
            frequency: note.frequency * (step / 12.0).exp2(),
            ..note
        })
    };
    melody.iter().flat_map(chord).collect()
}

#[track_caller]
pub fn assert_near(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "expected {expected}, got {actual}"
    );
}
