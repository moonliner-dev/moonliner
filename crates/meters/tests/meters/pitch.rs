//! How exactly known tuning errors are found.

use moonliner_meters::{Note, pitch_error};

use crate::sounds::{Playing, add_noise, add_note, assert_near, chords, melody, play, silence};

fn sharp(cents: f64) -> Playing {
    Playing {
        sharp: cents,
        ..Playing::default()
    }
}

#[test]
fn finds_how_sharp_or_flat_a_melody_is() {
    // From the lowest string of a bass to the top of a piano.
    for (pitch, length, cents) in [
        (28.0, 0.4, 95.0),
        (28.0, 0.4, -40.0),
        (64.0, 0.125, 0.0),
        (64.0, 0.125, 5.0),
        (93.0, 0.125, -95.0),
        (93.0, 0.125, 40.0),
    ] {
        let notes = melody(pitch, length);
        let error = pitch_error(&play(&notes, sharp(cents)), &notes).unwrap();
        assert_near(error.typical, cents, 1.0);
        assert_near(error.spread, 0.0, 1.0);
        assert_eq!(error.notes, notes.len(), "at pitch {pitch}");
    }
}

#[test]
fn measures_the_notes_of_a_chord_apart() {
    // A major chord, a minor seventh, and a major chord with an added ninth.
    for semitones in [
        &[0.0, 4.0, 7.0][..],
        &[0.0, 3.0, 7.0, 10.0],
        &[0.0, 2.0, 4.0, 7.0],
    ] {
        let notes = chords(&melody(57.0, 0.25), semitones);
        let error = pitch_error(&play(&notes, sharp(30.0)), &notes).unwrap();
        assert_near(error.typical, 30.0, 1.0);
        assert_near(error.spread, 0.0, 1.0);
        assert_eq!(error.notes, notes.len());
    }
}

#[test]
fn leaves_out_the_upper_note_of_an_octave() {
    let notes = chords(&melody(57.0, 0.25), &[0.0, 12.0]);
    let error = pitch_error(&play(&notes, sharp(-20.0)), &notes).unwrap();
    assert_near(error.typical, -20.0, 1.0);
    assert_eq!(error.notes, notes.len() / 2);
}

#[test]
fn leaves_out_notes_that_clash() {
    // The first two are a semitone apart, and the others are clear of them.
    let notes = chords(&melody(57.0, 0.25), &[0.0, 1.0, 7.0, 10.0]);
    let error = pitch_error(&play(&notes, sharp(30.0)), &notes).unwrap();
    assert_near(error.typical, 30.0, 1.0);
    assert_eq!(error.notes, notes.len() / 2);
}

#[test]
fn needs_thirty_waves_of_an_overtone() {
    // The fifth overtone has the shortest waves.
    let with_waves = |waves: f64| {
        let mut notes = melody(60.0, 0.25);
        for note in &mut notes {
            note.end = note.start + 0.05 + waves / (5.0 * note.frequency);
        }
        pitch_error(&play(&notes, sharp(10.0)), &notes)
    };
    assert_near(with_waves(31.0).unwrap().typical, 10.0, 1.0);
    assert_eq!(with_waves(29.0), None);
}

#[test]
fn takes_the_middle_of_vibrato() {
    // It is a few cents off, as the notes stop in the middle of a wave.
    for (vibrato, attack) in [(25.0, 0.3), (50.0, 0.1)] {
        let notes = melody(60.0, 0.5);
        let playing = Playing {
            sharp: -20.0,
            attack,
            vibrato,
            ..Playing::default()
        };
        let error = pitch_error(&play(&notes, playing), &notes).unwrap();
        assert_near(error.typical, -20.0, 3.0);
    }
}

#[test]
fn has_no_pitch_for_a_siren() {
    let notes = melody(60.0, 0.5);
    let playing = Playing {
        vibrato: 150.0,
        ..Playing::default()
    };
    assert_eq!(pitch_error(&play(&notes, playing), &notes), None);
}

#[test]
fn hears_both_speakers() {
    // Two speakers that push and pull at the same time would cancel out if added.
    let notes = melody(60.0, 0.25);
    let audio = play(&notes, sharp(30.0));
    for sides in [[1.0, 0.0], [0.0, 1.0], [1.0, -1.0]] {
        let placed: Vec<_> = audio
            .iter()
            .map(|frame| [frame[0] * sides[0], frame[1] * sides[1]])
            .collect();
        let error = pitch_error(&placed, &notes).unwrap();
        assert_near(error.typical, 30.0, 1.0);
        assert_eq!(error.notes, notes.len());
    }
}

#[test]
fn finds_a_tone_in_noise() {
    let notes = melody(60.0, 0.25);
    let mut audio = play(&notes, sharp(30.0));
    add_noise(&mut audio, 0.2);
    let error = pitch_error(&audio, &notes).unwrap();
    assert_near(error.typical, 30.0, 1.0);
}

#[test]
fn shows_when_the_notes_disagree() {
    let notes = melody(60.0, 0.25);
    let play_with = |cents: [f64; 4]| {
        let mut audio = silence(5.0);
        for (note, cents) in notes.iter().zip(cents.into_iter().cycle()) {
            add_note(&mut audio, note, sharp(cents));
        }
        pitch_error(&audio, &notes)
    };
    let one_in_four = play_with([10.0, 10.0, 10.0, 90.0]).unwrap();
    assert_near(one_in_four.typical, 10.0, 1.0);

    let halves = play_with([-10.0, 10.0, 10.0, -10.0]).unwrap();
    assert_near(halves.spread, 20.0, 1.0);

    assert_eq!(play_with([-20.0, 20.0, 20.0, -20.0]), None);
}

#[test]
fn measures_only_what_has_a_known_pitch() {
    let notes = melody(60.0, 0.25);
    let in_tune = play(&notes, sharp(0.0));
    let mut noise = silence(5.0);
    add_noise(&mut noise, 1.0);

    assert_eq!(pitch_error(&in_tune, &[]), None);
    assert_eq!(pitch_error(&silence(5.0), &notes), None);
    assert_eq!(pitch_error(&noise, &notes), None);
    // A rumble, which has all of its power where the notes are.
    let mut rumble = [0.0; 2];
    for frame in &mut noise {
        for (low, side) in rumble.iter_mut().zip(frame) {
            *low += (*side - *low) * 0.01;
            *side = *low;
        }
    }
    let low = melody(36.0, 0.25);
    assert_eq!(pitch_error(&noise, &low), None);
    // The audio ends before the notes do.
    assert_eq!(pitch_error(&in_tune[..48_000], &notes), None);
    // The track plays other notes, two semitones higher.
    assert_eq!(pitch_error(&play(&notes, sharp(200.0)), &notes), None);

    let clusters = chords(&notes, &[0.0, 1.0, 2.0]);
    assert_eq!(pitch_error(&play(&clusters, sharp(0.0)), &clusters), None);
    let short = melody(40.0, 0.05);
    assert_eq!(pitch_error(&play(&short, sharp(0.0)), &short), None);
    let impossible = Note {
        start: 2.0,
        end: 1.0,
        frequency: 0.0,
    };
    assert_eq!(pitch_error(&in_tune, &[impossible]), None);
}
