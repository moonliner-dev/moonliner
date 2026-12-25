//! How fast a recording is played.

use moonliner_engine::{BLOCK, Control, Settings, Time, samples};

use super::LONGEST;
use crate::{
    controls::Phrase,
    dsp::{Memo, hertz, ratio},
};

/// The fastest that a recording is played, which is eight octaves higher. What could be heard
/// before is then too high to hear.
const FASTEST: f64 = 256.0;

/// Plays recordings as fast as the pitch of a note needs.
#[derive(Clone)]
pub(super) struct Speed {
    semitones: Control,
    ratio: Memo<f64, f64>,
}

impl Speed {
    pub(super) fn new(settings: &mut Settings<'_>) -> Self {
        Self {
            semitones: settings.number(
                "semitones",
                "How far the sound is above the note.",
                0.0,
                -48.0..=48.0,
            ),
            ratio: Memo::new(),
        }
    }

    /// Adds the semitones to the pitches of a block, which are in hertz.
    pub(super) fn tune(&mut self, start: Time, hertz: &mut [f64; BLOCK]) {
        for (hertz, semitones) in hertz.iter_mut().zip(self.semitones.values(start)) {
            *hertz *= self.ratio.get(semitones, ratio);
        }
    }

    /// When a voice that starts at a time is this many samples further in a recording, in which
    /// the pitch `root` is heard. This is an hour later at most.
    pub(super) fn time(&self, phrase: &Phrase, start: Time, root: f64, distance: f64) -> Time {
        let (mut speed, mut phrase) = (self.clone(), phrase.clone());
        let (root, latest) = (hertz(root), start + samples(LONGEST));
        let range = self.semitones.range();
        let is_still = phrase.is_still() && range.start() >= range.end();
        let mut pitches = |start| {
            let mut hertz = phrase.play(start).hertz;
            speed.tune(start, &mut hertz);
            hertz
        };
        if is_still {
            let time = distance / of(pitches(start)[0], root);
            #[expect(
                clippy::cast_possible_truncation,
                reason = "a time that is too long becomes the longest there is"
            )]
            return start.saturating_add(time.ceil() as Time).min(latest);
        }
        let mut place = 0.0;
        for block in (start..latest).step_by(BLOCK) {
            for (hertz, now) in pitches(block).into_iter().zip(block..) {
                if place >= distance {
                    return now;
                }
                place += of(hertz, root);
            }
        }
        latest
    }
}

/// How many samples further in a recording each frame is than the one before. `root` is the pitch
/// that is heard in the recording, and both are in hertz.
pub(super) fn of(hertz: f64, root: f64) -> f64 {
    let speed = (hertz / root).min(FASTEST);
    // The last digits are rounded, but a recording that is played as it is mustn't change.
    if (speed - 1.0).abs() < 1e-9 {
        1.0
    } else {
        speed
    }
}
