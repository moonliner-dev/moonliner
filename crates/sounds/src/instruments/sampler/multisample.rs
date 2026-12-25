//! Instruments that are made of many recordings.

mod description;

use std::sync::Arc;

use moonliner_engine::{
    Frame, Instrument, Library, Note, Recording, Recordings, SILENCE, Settings, Time, Voice,
    samples,
};

pub use description::{Loop, Multisample, MultisampleError, Trigger, Zone};

use super::{
    layer::{Layer, Share},
    low_pass::LowPass,
    player::Player,
    repeat::{Repeat, Way},
    speed::Speed,
    stops::Stops,
    touch::Touch,
    voice::{SamplerSound, SamplerVoice},
};
use crate::{
    controls::{Envelope, Mode, Phrase, Phrasing},
    dsp::gain,
};

/// The recordings of an instrument, with what is known about them. All tracks share them.
struct Zones {
    zones: Vec<(Zone, Recording)>,
    velocity_crossfade: f64,
}

/// Plays all recordings that fit a note.
struct Multisampler {
    zones: Arc<Zones>,
    speed: Speed,
    stops: Stops,
    phrasing: Phrasing,
    envelope: Envelope,
    touch: Touch,
    low_pass: LowPass,
}

impl Multisample {
    /// Adds the instrument to a library. `recordings` are its [files](Self::files), each with the
    /// path in the description as its id.
    ///
    /// # Errors
    ///
    /// Returns every value that is wrong, and every recording that is missing.
    ///
    /// ```
    /// use moonliner_engine::{Library, Recording, Recordings};
    /// use moonliner_sounds::Multisample;
    ///
    /// /// Stands in for something that reads audio files.
    /// fn load(file: &str) -> Recording {
    ///     vec![[0.0; 2]; 48_000].into()
    /// }
    ///
    /// let bells: Multisample = serde_json::from_str(
    ///     r#"{
    ///         "name": "owner/bells",
    ///         "about": "Plays small bells.",
    ///         "envelope": { "releaseSeconds": 2 },
    ///         "zones": [
    ///             { "file": "soft.wav", "rootPitch": 72, "hiVelocity": 0.5 },
    ///             { "file": "hard.wav", "rootPitch": 72, "loVelocity": 0.5 }
    ///         ]
    ///     }"#,
    /// )?;
    /// let files = bells.files().into_iter();
    /// let recordings: Recordings = files.map(|file| (file.to_owned(), load(file))).collect();
    ///
    /// let mut library = Library::default();
    /// bells.add_to(&mut library, &recordings)?;
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn add_to(
        &self,
        library: &mut Library,
        recordings: &Recordings,
    ) -> Result<(), MultisampleError> {
        let problems = self.problems(recordings);
        if !problems.is_empty() {
            return Err(MultisampleError {
                name: self.name.clone(),
                problems,
            });
        }
        let zones = self.zones.iter().filter_map(|zone| {
            let recording = recordings.get(&zone.file)?;
            Some((zone.clone(), recording.clone()))
        });
        let zones = Arc::new(Zones {
            zones: zones.collect(),
            velocity_crossfade: self.velocity_crossfade,
        });
        let (envelope, velocity_to_level) = (self.envelope.clone(), self.velocity_to_level);
        let stops = self.stops;
        // A note that no recording fits is silent, so whoever writes notes has to know.
        let lowest = self.zones.iter().map(|zone| zone.lo_key).min();
        let highest = self.zones.iter().map(|zone| zone.hi_key).max();
        let about = format!(
            "{} It has the pitches from {} to {}.",
            self.about,
            lowest.unwrap_or_default(),
            highest.unwrap_or_default()
        );
        library.add_instrument(&self.name, about, move |settings: &mut Settings<'_>| {
            Multisampler {
                zones: zones.clone(),
                speed: Speed::new(settings),
                stops: Stops::new(settings, stops),
                phrasing: Phrasing::new(settings, Mode::Poly, 0),
                envelope: Envelope::new(settings, "", "the sound", &envelope, 0.0),
                touch: Touch::new(settings, velocity_to_level).with_dynamics(settings),
                low_pass: LowPass::new(settings),
            }
        });
        Ok(())
    }
}

impl Zone {
    fn share(&self, crossfade: f64) -> Share {
        Share {
            lowest: self.lo_velocity,
            highest: self.hi_velocity,
            crossfade,
        }
    }

    /// When a voice is over that plays the zone from a time onwards, if nothing else ends it. A
    /// loop never is.
    fn over(&self, recording: &Recording, speed: &Speed, phrase: &Phrase, start: Time) -> Time {
        if self.repeat.is_some() {
            return Time::MAX;
        }
        #[expect(clippy::cast_precision_loss, reason = "it is far below 2^52")]
        let length = recording.len() as f64;
        speed.time(phrase, start, self.root_pitch, length)
    }

    fn layer(&self, recording: &Recording, crossfade: f64) -> Layer {
        let repeat = self.repeat.as_ref().map(|repeat| {
            let place = repeat.place(recording);
            let crossfade = usize::try_from(samples(repeat.crossfade_seconds)).unwrap_or(0);
            Repeat::new(recording, Way::Forward, place, crossfade)
        });
        let player = Player::new(recording.clone(), repeat, 0);
        let share = self.share(crossfade);
        Layer::new(player, self.root_pitch, gain(self.gain_db), share)
    }
}

/// Recordings that start together, and when the last of them is over.
struct Part<'a> {
    phrase: Phrase,
    /// When the envelope lets go of them.
    let_go: Time,
    zones: Vec<&'a (Zone, Recording)>,
    start: Time,
    end: Time,
}

impl Multisampler {
    /// What a phrase plays when it starts or when it is let go.
    fn part(&self, notes: &[Note], index: usize, phrase: Phrase, trigger: Trigger) -> Part<'_> {
        let key = key(phrase.first_note());
        let earlier = notes[..index].iter().filter(|note| self::key(note) == key);
        let turn = earlier.count();
        let velocities = self.touch.range(phrase.velocities());
        let zones = self.zones.zones.iter().filter(|(zone, _)| {
            let share = zone.share(self.zones.velocity_crossfade);
            zone.trigger == trigger
                && (zone.lo_key..=zone.hi_key).contains(&key)
                && turn % zone.seq_length as usize + 1 == zone.seq_position as usize
                && share.is_heard(velocities)
        });
        let zones: Vec<_> = zones.collect();
        let start = match trigger {
            Trigger::Attack => phrase.start(),
            Trigger::Release => phrase.end,
        };
        let ends = zones
            .iter()
            .map(|(zone, recording)| zone.over(recording, &self.speed, &phrase, start));
        let end = phrase.cut(ends.max().unwrap_or(start));
        let repeats = zones.iter().any(|(zone, _)| zone.repeat.is_some());
        let let_go = if repeats || self.stops == Stops::WithNote {
            phrase.end
        } else {
            end
        };
        Part {
            end: match trigger {
                Trigger::Attack => end.min(self.envelope.over(phrase.start(), let_go)),
                Trigger::Release => end,
            },
            let_go,
            phrase,
            zones,
            start,
        }
    }

    /// What is heard when a note starts, and when it is let go.
    fn parts(&self, notes: &[Note], index: usize, phrase: Phrase) -> [Part<'_>; 2] {
        let last = phrase.last();
        [
            self.part(notes, index, phrase, Trigger::Attack),
            self.part(notes, index, last, Trigger::Release),
        ]
    }

    fn voice(&self, part: Part<'_>, envelope: Option<(Envelope, Time)>) -> PartVoice {
        let crossfade = self.zones.velocity_crossfade;
        let layers = part.zones.iter();
        let sound = SamplerSound {
            layers: layers
                .map(|(zone, recording)| zone.layer(recording, crossfade))
                .collect(),
            phrase: part.phrase,
            speed: self.speed.clone(),
            low_pass: self.low_pass.clone(),
            envelope,
            touch: self.touch.clone(),
            rises_from: None,
            falls_until: None,
        };
        PartVoice {
            start: part.start,
            end: part.end,
            voice: SamplerVoice::new(sound, part.start),
        }
    }
}

impl Instrument for Multisampler {
    fn end(&self, notes: &[Note], index: usize) -> Time {
        self.phrasing.end(notes, index, |phrase| {
            let parts = self.parts(notes, index, phrase.clone());
            parts[0].end.max(parts[1].end)
        })
    }

    fn play(&self, notes: &[Note], index: usize) -> Box<dyn Voice> {
        self.phrasing.voice(notes, index, |phrase| {
            let [attack, release] = self.parts(notes, index, phrase);
            let envelope = (self.envelope.clone(), attack.let_go);
            MultisampleVoice([
                self.voice(attack, Some(envelope)),
                self.voice(release, None),
            ])
        })
    }
}

/// Plays what is heard when a note starts, and when it is let go.
struct MultisampleVoice([PartVoice; 2]);

struct PartVoice {
    start: Time,
    end: Time,
    voice: SamplerVoice,
}

impl Voice for MultisampleVoice {
    fn process(&mut self, start: Time, out: &mut [Frame]) {
        for part in &mut self.0 {
            let place = |time: Time| {
                let place = usize::try_from(time.saturating_sub(start)).unwrap_or(0);
                place.min(out.len())
            };
            let (from, to) = (place(part.start), place(part.end));
            if from >= to {
                continue;
            }
            let mut block = SILENCE;
            part.voice
                .process(start.max(part.start), &mut block[from..to]);
            for (sum, frame) in out[from..to].iter_mut().zip(&block[from..to]) {
                *sum = [sum[0] + frame[0], sum[1] + frame[1]];
            }
        }
    }
}

/// The key that is closest to the pitch of a note.
fn key(note: &Note) -> u8 {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a pitch is from 0 to 127"
    )]
    {
        libm::round(note.pitch) as u8
    }
}
