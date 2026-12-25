//! Playing a recording as an instrument.

mod player;
mod resampler;
mod speed;
mod voice;

use moonliner_engine::{Control, Instrument, Note, Recording, Settings, Time, Voice, samples};

use crate::{
    controls::{Envelope, Phrase, Phrasing, UsualEnvelope, VelocityToLevel},
    dsp::hertz,
};
use player::Player;
use speed::Speed;
use voice::{SamplerSound, SamplerVoice};

/// The longest recording that a score can use, in seconds.
const LONGEST: f64 = 3600.0;

/// Plays one recording at the pitch of every note.
pub(crate) struct Sampler {
    /// The recording as it is played, which is from its end to its start if it is reversed.
    recording: Recording,
    is_reversed: bool,
    root: Control,
    speed: Speed,
    /// Where in the recording a note starts and stops.
    part: [Control; 2],
    stops_with_note: bool,
    phrasing: Phrasing,
    envelope: Envelope,
    velocity: VelocityToLevel,
}

/// How the sound of a voice ends.
struct Ending {
    at: Time,
    /// When the envelope starts to fade.
    let_go: Time,
    /// Whether it stops in the middle of the recording, where it would click.
    is_sudden: bool,
}

impl Sampler {
    pub(crate) fn new(settings: &mut Settings<'_>) -> Self {
        let mut recording = settings.recording("recording", "The sound to play.");
        let root = settings.number(
            "rootPitch",
            "The pitch that is heard in the recording. A note of this pitch plays it as it is, \
             and all others play it higher or lower, and so faster or slower. Fractions tune a \
             recording that is between two keys.",
            60.0,
            0.0..=127.0,
        );
        let speed = Speed::new(settings);
        let part = [
            settings.number(
                "startSeconds",
                "Where in the recording a note starts. What comes before is left out.",
                0.0,
                0.0..=LONGEST,
            ),
            settings.number(
                "endSeconds",
                "Where in the recording a note stops, if it is before the end of the recording.",
                LONGEST,
                0.0..=LONGEST,
            ),
        ];
        let is_reversed = settings.choice(
            "direction",
            "Which way the recording is played. `backward` starts at `endSeconds` and goes back \
             to `startSeconds`, so that a drum swells up and then stops.",
            &[("forward", false), ("backward", true)],
        );
        if is_reversed {
            recording = recording.iter().rev().copied().collect();
        }
        let stops_with_note = settings.choice(
            "stops",
            "What ends the sound. `byItself` plays the recording to its end, however short the \
             note is, which suits drums. `withNote` lets it fade when the note ends, which suits \
             chords and melodies.",
            &[("byItself", false), ("withNote", true)],
        );
        Self {
            recording,
            is_reversed,
            root,
            speed,
            part,
            stops_with_note,
            phrasing: Phrasing::new(settings, 0),
            envelope: Envelope::new(settings, "", "the sound", &UsualEnvelope::default(), 0.0),
            velocity: VelocityToLevel::new(settings, 1.0),
        }
    }

    /// A part of the recording as it is played, for a note that starts at a time.
    fn place(&self, part: &[Control; 2], start: Time) -> [usize; 2] {
        let length = self.recording.len();
        let place = |knob: &Control| {
            let place = usize::try_from(samples(knob.at(start))).unwrap_or(0);
            place.min(length)
        };
        let [start, end] = [place(&part[0]), place(&part[1])];
        if self.is_reversed {
            [length - end, length - start]
        } else {
            [start, end]
        }
    }

    /// How a voice ends if no other note stops it.
    fn ending(&self, phrase: &Phrase) -> Ending {
        let start = phrase.start();
        let fades_at = |let_go: Time| Ending {
            at: self.envelope.over(start, let_go),
            let_go,
            is_sudden: false,
        };
        let [from, to] = self.place(&self.part, start);
        #[expect(clippy::cast_precision_loss, reason = "it is far below 2^52")]
        let distance = to.saturating_sub(from) as f64;
        let played = self
            .speed
            .time(phrase, start, self.root.at(start), distance);
        // Without a sustain, the envelope can be over long before the recording is.
        let faded = fades_at(if self.stops_with_note {
            phrase.end
        } else {
            played
        });
        if faded.at < played {
            faded
        } else {
            Ending {
                at: played,
                is_sudden: to < self.recording.len(),
                ..faded
            }
        }
    }
}

impl Instrument for Sampler {
    fn end(&self, notes: &[Note], index: usize) -> Time {
        self.phrasing
            .end(notes, index, |phrase| self.ending(phrase).at)
    }

    fn play(&self, notes: &[Note], index: usize) -> Box<dyn Voice> {
        self.phrasing.voice(notes, index, |phrase| {
            let start = phrase.start();
            let ending = self.ending(&phrase);
            let [place, _] = self.place(&self.part, start);
            let player = Player::new(self.recording.clone(), place);
            let sound = SamplerSound {
                phrase,
                player,
                root: hertz(self.root.at(start)),
                speed: self.speed.clone(),
                envelope: self.envelope.clone(),
                let_go: ending.let_go,
                velocity: self.velocity.clone(),
                rises_from: (place > 0).then_some(start),
                falls_until: ending.is_sudden.then_some(ending.at),
            };
            SamplerVoice::new(sound, start)
        })
    }
}
