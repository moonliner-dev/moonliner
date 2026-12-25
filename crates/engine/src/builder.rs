//! Building the mixer that a score describes.

use std::{collections::HashMap, iter, sync::Arc};

use moonliner_score::{
    self as score, Channel, Knob, MASTER, Problem, Problems, Source, Tick, Timeline, ValidScore,
};

use crate::{
    audio::{BLOCK_TIME, Delay, SILENCE, Time, samples},
    clip::Clip,
    control::{Control, Faded},
    library::{Library, Recordings},
    settings::Settings,
    sound::{Effect, Note},
    strip::{Cue, Fader, Input, Part, Sidechain, Slot, Sound, Strip},
};

pub(crate) struct Builder<'a> {
    score: &'a ValidScore,
    library: &'a Library,
    /// The recordings of the score. One that isn't loaded is silent.
    recordings: Recordings,
    timeline: Timeline,
    strips: Vec<Strip>,
    /// When the last sound comes out of each strip, not counting its lag.
    ends: Vec<Time>,
    /// What goes into the strips that are still to come, by their id.
    cables: HashMap<&'a str, Vec<Cable>>,
    problems: Vec<Problem>,
}

/// A song that is ready to play.
pub(crate) struct Song {
    pub(crate) strips: Vec<Strip>,
    /// How long the strips have to run before the song comes out. These are whole blocks.
    pub(crate) lead: Time,
    pub(crate) length: Time,
    /// When everything has rung out.
    pub(crate) end: Time,
}

/// Sound that goes from a strip to a later one.
struct Cable {
    from: usize,
    gain: Faded,
}

/// An effect, and the strip that it listens to.
struct Fitted {
    effect: Box<dyn Effect>,
    sidechain: Option<usize>,
}

/// The parts of a strip that come from the score.
struct Parts<'a> {
    id: &'a str,
    cues: Vec<Cue>,
    effects: &'a [score::Effect],
    gain_db: &'a Knob,
    pan: &'a Knob,
}

impl<'a> Builder<'a> {
    pub(crate) fn new(
        score: &'a ValidScore,
        library: &'a Library,
        recordings: &Recordings,
    ) -> Self {
        let mut problems = Vec::new();
        let recordings = score.recordings.iter().enumerate().map(|(i, recording)| {
            let loaded = recordings.get(&recording.id).cloned();
            if loaded.is_none() {
                problems.push(Problem {
                    path: format!("recordings[{i}] ({})", recording.id),
                    message: "isn't loaded".to_owned(),
                });
            }
            (recording.id.clone(), loaded.unwrap_or_default())
        });
        Self {
            score,
            library,
            recordings: recordings.collect(),
            timeline: Timeline::new(score),
            strips: Vec::new(),
            ends: Vec::new(),
            cables: HashMap::new(),
            problems,
        }
    }

    pub(crate) fn build(mut self) -> Result<Song, Problems> {
        for source in self.score.mixing_order() {
            self.source(source);
        }
        let master = &self.score.master;
        let parts = Parts {
            id: MASTER,
            cues: Vec::new(),
            effects: &master.effects,
            gain_db: &master.gain_db,
            pan: &Knob::default(),
        };
        let master = self.strip(parts, MASTER);
        if !self.problems.is_empty() {
            return Err(Problems(self.problems));
        }

        let latest = self.strips[master].fader.lag;
        let lead = (latest + BLOCK_TIME - 1) / BLOCK_TIME * BLOCK_TIME;
        for strip in &mut self.strips {
            strip.wait = Delay::new(lead - strip.fader.lag);
        }
        let length = self.time(self.score.length);
        Ok(Song {
            length,
            end: length.max(self.ends[master]),
            strips: self.strips,
            lead,
        })
    }

    fn source(&mut self, source: Source) {
        let score = self.score;
        let cues = match source {
            Source::Track(i) => self.notes(&score.tracks[i], &source.path(score)),
            Source::AudioTrack(i) => self.clips(&score.audio_tracks[i]),
            Source::Bus(_) => Vec::new(),
        };
        let channel = source.channel(score);
        let parts = Parts {
            id: source.id(score),
            cues,
            effects: &channel.effects,
            gain_db: &channel.gain_db,
            pan: &channel.pan,
        };
        let strip = self.strip(parts, &format!("{}.channel", source.path(score)));
        self.connect(strip, channel);
    }

    fn notes(&mut self, track: &score::Track, path: &str) -> Vec<Cue> {
        let library = self.library;
        let score::Instrument { name, settings } = &track.instrument;
        let path = format!("{path}.instrument");
        let Some(entry) = library.instruments.get(name) else {
            let known: Vec<_> = library.instruments.keys().map(String::as_str).collect();
            let path = format!("{path}.name");
            self.problems
                .push(Problem::unknown(path, name, "instruments", &known));
            return Vec::new();
        };
        let mut settings = Settings::new(settings, false, &path, &self.timeline, &self.recordings);
        let instrument = (entry.make)(&mut settings);
        self.problems.extend(settings.finish());

        let timeline = &self.timeline;
        let notes = track.notes.iter().map(|note| Note {
            start: self.time(note.at),
            end: self.time(note.at + note.length),
            pitch: note.pitch,
            velocity: note.velocity,
            frequency: Control::frequency(note.pitch, &note.bend, note.at, timeline),
        });
        let part = Arc::new(Part {
            instrument,
            notes: notes.collect(),
        });
        let cues = track.notes.iter().enumerate().map(|(i, note)| Cue {
            start: part.notes[i].start,
            end: part.instrument.end(&part.notes, i),
            gain: Control::gain(&note.gain_db, note.at, timeline).into(),
            sound: Sound::Note(part.clone(), i),
        });
        cues.collect()
    }

    fn clips(&self, track: &score::AudioTrack) -> Vec<Cue> {
        let cues = track.clips.iter().filter_map(|clip| {
            let recording = self.recordings.get(&clip.recording)?.clone();
            let (start, end) = (self.time(clip.at), self.time(clip.at + clip.length));
            let sound = Clip::new(clip, recording, start, end);
            Some(Cue {
                start: sound.start,
                end: sound.end,
                gain: Control::gain(&clip.gain_db, clip.at, &self.timeline).into(),
                sound: Sound::Clip(sound),
            })
        });
        // A clip that fades in starts a little early, and maybe before the one before it.
        let mut cues: Vec<_> = cues.collect();
        cues.sort_by_key(|cue| cue.start);
        cues
    }

    fn time(&self, tick: Tick) -> Time {
        samples(self.timeline.seconds(tick))
    }

    /// Adds a strip after all that it gets sound from, and returns its place.
    fn strip(&mut self, parts: Parts<'_>, path: &str) -> usize {
        let effects = parts.effects.iter().enumerate();
        let effects: Vec<Fitted> = effects
            .filter_map(|(i, effect)| self.effect(effect, &format!("{path}.effects[{i}]")))
            .collect();
        let cables = self.cables.remove(parts.id).unwrap_or_default();

        let cues_end = parts.cues.iter().map(|cue| cue.end);
        let cables_end = cables.iter().map(|cable| self.ends[cable.from]);
        let mut end = cues_end.chain(cables_end).max().unwrap_or(0);
        for Fitted { effect, sidechain } in &effects {
            // An effect can make sound from what it listens to.
            end = end.max(sidechain.map_or(0, |from| self.ends[from]));
            end = end.saturating_add(effect.tail());
        }
        self.ends.push(end);

        let lag = self.earliest_lag(&cables, &effects);
        let mut late = lag;
        let slots = effects.into_iter().map(|Fitted { effect, sidechain }| {
            let sidechain = sidechain.map(|from| Sidechain {
                from,
                wait: Delay::new(late - self.strips[from].fader.lag),
            });
            let slot = Slot {
                lag: late,
                effect,
                sidechain,
            };
            late += slot.effect.latency();
            slot
        });
        let effects = slots.collect();
        let inputs = cables.into_iter().map(|Cable { from, gain }| Input {
            from,
            gain,
            wait: Delay::new(lag - self.strips[from].fader.lag),
        });
        self.strips.push(Strip {
            id: parts.id.to_owned(),
            lag,
            cues: parts.cues.into_iter(),
            playing: Vec::new(),
            inputs: inputs.collect(),
            effects,
            fader: Fader {
                lag: late,
                gain: Control::gain(parts.gain_db, 0, &self.timeline).into(),
                pan: Control::number(parts.pan, 0, &self.timeline).into(),
            },
            before_fader: SILENCE,
            output: SILENCE,
            wait: Delay::new(0),
            aligned: SILENCE,
        });
        self.strips.len() - 1
    }

    /// How late a strip has to be at its top. Sound can be held back but never brought
    /// forward, so it has to wait for the latest of all that it hears.
    fn earliest_lag(&self, cables: &[Cable], effects: &[Fitted]) -> Time {
        let lag_of = |strip: usize| self.strips[strip].fader.lag;
        let mut lag = cables
            .iter()
            .map(|cable| lag_of(cable.from))
            .max()
            .unwrap_or(0);
        let mut added = 0;
        for Fitted { effect, sidechain } in effects {
            if let Some(from) = sidechain {
                lag = lag.max(lag_of(*from) - added);
            }
            added += effect.latency();
        }
        lag
    }

    /// Makes an effect, and finds the strip that it listens to.
    fn effect(&mut self, effect: &score::Effect, path: &str) -> Option<Fitted> {
        let library = self.library;
        let Some(entry) = library.effects.get(&effect.name) else {
            let known: Vec<_> = library.effects.keys().map(String::as_str).collect();
            let path = format!("{path}.name");
            self.problems
                .push(Problem::unknown(path, &effect.name, "effects", &known));
            return None;
        };
        let sidechain = effect.sidechain.as_ref();
        let sidechain =
            sidechain.and_then(|id| self.strips.iter().position(|strip| strip.id == *id));
        let mut settings = Settings::new(
            &effect.settings,
            sidechain.is_some(),
            path,
            &self.timeline,
            &self.recordings,
        );
        let effect = (entry.make)(&mut settings);
        self.problems.extend(settings.finish());
        Some(Fitted { effect, sidechain })
    }

    /// Runs cables from a strip to where its sound goes.
    fn connect(&mut self, from: usize, channel: &'a Channel) {
        let output = channel.output.as_deref().unwrap_or(MASTER);
        let sends = channel.sends.iter().map(|send| (&*send.to, &send.gain_db));
        for (to, gain_db) in iter::once((output, &Knob::default())).chain(sends) {
            self.cables.entry(to).or_default().push(Cable {
                from,
                gain: Control::gain(gain_db, 0, &self.timeline).into(),
            });
        }
    }
}
