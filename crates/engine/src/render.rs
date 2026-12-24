//! Turning a score into audio.

use moonliner_score::{Timeline, Track, ValidScore};

use crate::{
    mix::{from_db, from_pan, from_velocity},
    tone::{RELEASE, Tone},
};

/// Audio samples in one second.
pub const SAMPLE_RATE: u32 = 48_000;

/// One sample for the left speaker and one for the right, where 1 is full level.
pub type Frame = [f32; 2];

/// Renders a score from start to finish.
///
/// The audio is a little longer than the song, so that the last notes can fade out. It
/// can go above full level if a track is turned up, or if many loud notes play at once.
///
/// A minute of audio takes 23 MB of memory.
#[must_use]
pub fn render(score: &ValidScore) -> Vec<Frame> {
    let timeline = Timeline::new(score);
    let mut audio = vec![[0.0; 2]; sample_at(timeline.seconds(score.length) + RELEASE)];
    for track in &score.tracks {
        add_track(&mut audio, track, &timeline);
    }
    audio
}

fn add_track(audio: &mut [Frame], track: &Track, timeline: &Timeline) {
    let gain = from_db(track.gain_db);
    let pan = from_pan(track.pan);
    for note in &track.notes {
        let start = timeline.seconds(note.at);
        let end = timeline.seconds(note.at + note.length);
        let tone = Tone::new(note.pitch, end - start);
        let gain = gain * from_velocity(note.velocity);

        let samples = sample_at(start)..sample_at(end + RELEASE);
        for (frame, i) in audio[samples].iter_mut().zip(0_u32..) {
            let level = tone.level(f64::from(i) / f64::from(SAMPLE_RATE)) * gain;
            for (sample, side) in frame.iter_mut().zip(pan) {
                *sample += to_sample(level * side);
            }
        }
    }
}

/// The sample that is closest to a time in seconds.
fn sample_at(seconds: f64) -> usize {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a time in a valid score is never negative, and is an hour at most"
    )]
    {
        libm::round(seconds * f64::from(SAMPLE_RATE)) as usize
    }
}

fn to_sample(level: f64) -> f32 {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "samples are stored as 32-bit numbers, which is far finer than anyone hears"
    )]
    {
        level as f32
    }
}
