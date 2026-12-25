//! Playing a recording as an instrument.

mod low_pass;
mod player;
mod repeat;
mod resampler;
mod speed;
mod voice;

use moonliner_engine::{Control, Instrument, Note, Recording, Settings, Time, Voice, samples};

use crate::{
    controls::{Envelope, Phrase, Phrasing, UsualEnvelope, VelocityToLevel},
    dsp::hertz,
};
use low_pass::LowPass;
use player::Player;
use repeat::{Repeat, Way};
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
    loop_way: Option<Way>,
    /// Where in the recording the loop starts and ends.
    loop_part: [Control; 2],
    crossfade: Control,
    stops_with_note: bool,
    phrasing: Phrasing,
    envelope: Envelope,
    velocity: VelocityToLevel,
    low_pass: LowPass,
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
             chords and melodies. A loop always stops with the note.",
            &[("byItself", false), ("withNote", true)],
        );
        let loop_way = settings.choice(
            "loop",
            "Whether a part of the recording repeats for as long as the note is held, so that a \
             short recording can play a long note. `forward` starts the part again and again, and \
             `pingPong` plays it forwards and backwards in turn.",
            &[
                ("off", None),
                ("forward", Some(Way::Forward)),
                ("pingPong", Some(Way::PingPong)),
            ],
        );
        Self {
            recording,
            is_reversed,
            root,
            speed,
            part,
            loop_way,
            loop_part: [
                settings.number(
                    "loopStartSeconds",
                    "Where in the recording the loop starts. After the attack, where the sound \
                     has settled, it is heard the least. A `forward` loop has to start above 0 to \
                     be smooth, because its end turns into what comes before its start.",
                    0.0,
                    0.0..=LONGEST,
                ),
                settings.number(
                    "loopEndSeconds",
                    "Where in the recording the loop ends, if it is before `endSeconds`. Nothing \
                     repeats if this isn't after the start of the loop.",
                    LONGEST,
                    0.0..=LONGEST,
                ),
            ],
            crossfade: settings.number(
                "loopCrossfadeSeconds",
                "How long the end of a `forward` loop takes to turn into its start, which hides \
                 the place where it repeats. It can't be longer than the loop, or than what comes \
                 before the loop in the recording.",
                0.05,
                0.0..=10.0,
            ),
            stops_with_note: stops_with_note || loop_way.is_some(),
            phrasing: Phrasing::new(settings, 0),
            envelope: Envelope::new(settings, "", "the sound", &UsualEnvelope::default(), 0.0),
            velocity: VelocityToLevel::new(settings, 1.0),
            low_pass: LowPass::new(settings),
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

    /// The part that repeats, if there is one.
    fn loop_place(&self, start: Time) -> Option<[usize; 2]> {
        let [_, latest] = self.place(&self.part, start);
        let [from, to] = self.place(&self.loop_part, start);
        let to = to.min(latest);
        (self.loop_way.is_some() && from < to).then_some([from, to])
    }

    fn repeat(&self, start: Time) -> Option<Repeat> {
        let (way, place) = (self.loop_way?, self.loop_place(start)?);
        let crossfade = usize::try_from(samples(self.crossfade.at(start))).unwrap_or(0);
        Some(Repeat::new(&self.recording, way, place, crossfade))
    }

    /// How a voice ends if no other note stops it.
    fn ending(&self, phrase: &Phrase) -> Ending {
        let start = phrase.start();
        let fades_at = |let_go: Time| Ending {
            at: self.envelope.over(start, let_go),
            let_go,
            is_sudden: false,
        };
        if self.loop_place(start).is_some() {
            return fades_at(phrase.end);
        }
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
            let player = Player::new(self.recording.clone(), self.repeat(start), place);
            let sound = SamplerSound {
                phrase,
                player,
                root: hertz(self.root.at(start)),
                speed: self.speed.clone(),
                low_pass: self.low_pass.clone(),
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
