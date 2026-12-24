//! How exactly known timing errors are found.

use std::collections::BTreeSet;

use moonliner_meters::{Note, timing_error};

use crate::sounds::{Playing, add_noise, assert_near, chords, melody, play, samples, silence};

fn starts(notes: &[Note]) -> Vec<f64> {
    notes.iter().map(|note| note.start).collect()
}

#[test]
fn finds_how_late_or_early_a_track_is() {
    for (pitch, late) in [(28.0, -0.03), (45.0, 0.25), (69.0, 0.0), (81.0, 0.07)] {
        let notes = melody(pitch, 0.125);
        let playing = Playing {
            late,
            ..Playing::default()
        };
        let error = timing_error(&play(&notes, playing), &starts(&notes)).unwrap();
        assert_near(error.typical, late * 1000.0, 5.0);
        assert_near(error.spread, 0.0, 8.0);
        assert_eq!(error.notes, notes.len());
    }
}

#[test]
fn is_fair_to_sounds_that_swell_in() {
    // Halfway up the swell, a note would be late by half of it.
    for (attack, vibrato, late) in [(0.1, 0.0, 0.0), (0.3, 0.0, 0.08), (0.4, 50.0, 0.0)] {
        let notes = melody(60.0, 0.5);
        let playing = Playing {
            late,
            attack,
            vibrato,
            ..Playing::default()
        };
        let error = timing_error(&play(&notes, playing), &starts(&notes)).unwrap();
        let extra = error.typical - late * 1000.0;
        assert!(
            (0.0..=attack * 200.0 + 5.0).contains(&extra),
            "{extra} ms too late with an attack of {attack} s"
        );
    }
}

#[test]
fn measures_drums() {
    // Bursts of noise that die away, at the even pace of a hi-hat. The first is right at
    // the start of the audio.
    let hits: Vec<f64> = (0..32).map(|i| f64::from(i) * 0.125).collect();
    for late in [0.0, 0.05] {
        let mut audio = silence(5.0);
        add_noise(&mut audio, 1.0);
        let mut level = 0.0;
        let mut next = hits.iter().map(|hit| samples(hit + late)).peekable();
        for (i, frame) in audio.iter_mut().enumerate() {
            level = if next.next_if_eq(&i).is_some() {
                1.0
            } else {
                level * 0.9985
            };
            *frame = frame.map(|sample| sample * level);
        }
        let error = timing_error(&audio, &hits).unwrap();
        assert_near(error.typical, late * 1000.0, 5.0);
        assert_eq!(error.notes, hits.len());
    }
}

#[test]
fn reports_the_smaller_error_of_evenly_spaced_notes() {
    // The notes are 0.125 seconds apart, so 0.08 late is the same as 0.045 early.
    let notes: Vec<Note> = (0..40)
        .map(|i| Note {
            start: 0.5 + f64::from(i) * 0.125,
            end: 0.6 + f64::from(i) * 0.125,
            frequency: 440.0,
        })
        .collect();
    for (late, reported) in [(0.0, 0.0), (0.045, 45.0), (0.08, -45.0)] {
        let playing = Playing {
            late,
            ..Playing::default()
        };
        let error = timing_error(&play(&notes, playing), &starts(&notes)).unwrap();
        assert_near(error.typical, reported, 5.0);
    }
}

#[test]
fn counts_a_chord_as_one_note() {
    let single = melody(57.0, 0.25);
    let notes = chords(&single, &[0.0, 4.0, 7.0]);
    let playing = Playing {
        late: 0.04,
        ..Playing::default()
    };
    let error = timing_error(&play(&notes, playing), &starts(&notes)).unwrap();
    assert_near(error.typical, 40.0, 5.0);
    assert_eq!(error.notes, single.len());
}

#[test]
fn shows_how_loosely_a_track_is_played() {
    let written = melody(60.0, 0.25);
    let played: Vec<Note> = written
        .iter()
        .zip([0.0, 0.03].into_iter().cycle())
        .map(|(note, late)| Note {
            start: note.start + late,
            ..*note
        })
        .collect();
    let error = timing_error(&play(&played, Playing::default()), &starts(&written)).unwrap();
    assert_near(error.spread, 30.0, 8.0);
}

#[test]
fn measures_only_what_starts_near_the_notes() {
    let notes = melody(60.0, 0.25);
    let audio = play(&notes, Playing::default());
    let mut noise = silence(5.0);
    add_noise(&mut noise, 1.0);
    let held = Note {
        start: 0.0,
        end: 5.0,
        frequency: 220.0,
    };

    assert_eq!(timing_error(&audio, &[]), None);
    assert_eq!(timing_error(&[], &starts(&notes)), None);
    assert_eq!(timing_error(&silence(5.0), &starts(&notes)), None);
    assert_eq!(timing_error(&noise, &starts(&notes)), None);
    let one_long_note = play(&[held], Playing::default());
    assert_eq!(timing_error(&one_long_note, &starts(&notes)), None);
    // Times that have nothing to do with the track.
    let others: BTreeSet<u32> = (0..24).map(|i| i * i * 7919 % 4_000).collect();
    let others: Vec<f64> = others
        .into_iter()
        .map(|ms| f64::from(ms) / 1000.0)
        .collect();
    assert_eq!(timing_error(&audio, &others), None);
}
