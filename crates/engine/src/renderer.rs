//! Turning a score into audio.

use std::{collections::HashMap, iter};

use moonliner_score::{
    self as score, Channel, Knob, Problem, Problems, Source, Tick, Timeline, ValidScore,
};

use crate::{
    audio::{BLOCK, BLOCK_TIME, Block, Delay, SILENCE, Sample, samples},
    clip::Clip,
    control::Control,
    library::{Library, Recordings},
    settings::Settings,
    sound::{Effect, Note},
    strip::{Fader, Input, Playing, Sidechain, Slot, Strip},
};

/// The id of the last strip.
const MASTER: &str = "master";

/// Renders a score from start to finish.
///
/// It is an iterator over the blocks of the finished mix. While it runs, the sound of each
/// track and bus is there as well. It knows how many blocks are left, and it stops for
/// good when it is dropped.
///
/// The audio goes on after the song until everything has rung out. It can go above full
/// level if a track is turned up, or if many loud notes play at once.
pub struct Renderer {
    /// Each strip comes after all that it gets sound from. The master is the last.
    strips: Vec<Strip>,
    now: Sample,
    end: Sample,
}

impl Renderer {
    /// Gets ready to render a score.
    ///
    /// # Errors
    ///
    /// Returns everything in the score that doesn't fit the instruments, the effects and
    /// the recordings.
    pub fn new(
        score: &ValidScore,
        library: &Library,
        recordings: &Recordings,
    ) -> Result<Self, Problems> {
        let mut builder = Builder {
            score,
            library,
            recordings,
            timeline: Timeline::new(score),
            strips: Vec::new(),
            ends: Vec::new(),
            cables: HashMap::new(),
            problems: Vec::new(),
        };
        builder.check_recordings();
        for source in score.mixing_order() {
            builder.source(source);
        }
        builder.master();
        if builder.problems.is_empty() {
            Ok(builder.finish())
        } else {
            Err(Problems(builder.problems))
        }
    }

    /// The sound of a track or a bus in the block that was rendered last, after its volume
    /// and pan. If there are no sends and nothing happens in the master, all sounds that go
    /// to the master add up to the mix.
    #[must_use]
    pub fn source(&self, id: &str) -> Option<&Block> {
        let strip = self.strips.iter().find(|strip| strip.id == id)?;
        Some(&strip.aligned)
    }

    fn render(&mut self) -> Block {
        for i in 0..self.strips.len() {
            let (earlier, rest) = self.strips.split_at_mut(i);
            rest[0].process(self.now, earlier);
        }
        self.now += BLOCK_TIME;
        self.strips.last().map_or(SILENCE, |master| master.aligned)
    }
}

impl Iterator for Renderer {
    type Item = Block;

    fn next(&mut self) -> Option<Block> {
        (self.now < self.end).then(|| self.render())
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let left = usize::try_from(self.end - self.now).unwrap_or(0);
        (left.div_ceil(BLOCK), Some(left.div_ceil(BLOCK)))
    }
}

impl ExactSizeIterator for Renderer {}

struct Builder<'a> {
    score: &'a ValidScore,
    library: &'a Library,
    recordings: &'a Recordings,
    timeline: Timeline,
    strips: Vec<Strip>,
    /// When the last sound comes out of each strip, not counting its lag.
    ends: Vec<Sample>,
    /// What goes into the strips that are still to come, by their id.
    cables: HashMap<&'a str, Vec<Cable>>,
    problems: Vec<Problem>,
}

/// Sound that goes from a strip to a later one.
struct Cable {
    from: usize,
    gain: Control,
}

/// The parts of a strip that come from the score.
struct Parts<'a> {
    id: &'a str,
    voices: Vec<Playing>,
    effects: &'a [score::Effect],
    gain_db: &'a Knob,
    pan: &'a Knob,
}

impl<'a> Builder<'a> {
    fn check_recordings(&mut self) {
        for (i, recording) in self.score.recordings.iter().enumerate() {
            if !self.recordings.contains_key(&recording.id) {
                self.problems.push(Problem {
                    path: format!("recordings[{i}]"),
                    message: "isn't loaded".to_owned(),
                });
            }
        }
    }

    fn source(&mut self, source: Source) {
        let score: &'a ValidScore = self.score;
        let (id, voices, channel, path) = match source {
            Source::Track(i) => {
                let track = &score.tracks[i];
                let path = format!("tracks[{i}]");
                (&track.id, self.notes(track, &path), &track.channel, path)
            }
            Source::AudioTrack(i) => {
                let track = &score.audio_tracks[i];
                let path = format!("audioTracks[{i}]");
                (&track.id, self.clips(track), &track.channel, path)
            }
            Source::Bus(i) => {
                let bus = &score.buses[i];
                (&bus.id, Vec::new(), &bus.channel, format!("buses[{i}]"))
            }
        };
        self.strip(
            Parts {
                id,
                voices,
                effects: &channel.effects,
                gain_db: &channel.gain_db,
                pan: &channel.pan,
            },
            &format!("{path}.channel"),
        );
        self.connect(channel);
    }

    fn master(&mut self) {
        let master = &self.score.master;
        let parts = Parts {
            id: MASTER,
            voices: Vec::new(),
            effects: &master.effects,
            gain_db: &master.gain_db,
            pan: &Knob::default(),
        };
        self.strip(parts, "master");
    }

    fn notes(&mut self, track: &score::Track, path: &str) -> Vec<Playing> {
        let library = self.library;
        let score::Instrument { name, settings } = &track.instrument;
        let path = format!("{path}.instrument");
        let make = library.instruments.get(name);
        let Some(make) = self.known(make, library.instruments.keys(), &path) else {
            return Vec::new();
        };
        let mut settings = Settings::new(settings, false, &path, &self.timeline);
        let instrument = make(&mut settings);
        self.problems.extend(settings.finish());

        let voices = track.notes.iter().map(|note| {
            let (start, end) = self.stretch(note.at, note.length);
            Playing {
                start,
                gain: Control::gain(&note.gain_db, note.at, &self.timeline),
                voice: instrument.play(Note {
                    start,
                    end,
                    velocity: note.velocity,
                    frequency: Control::frequency(note.pitch, &note.bend, note.at, &self.timeline),
                }),
            }
        });
        voices.collect()
    }

    fn clips(&self, track: &score::AudioTrack) -> Vec<Playing> {
        let voices = track.clips.iter().filter_map(|clip| {
            let recording = self.recordings.get(&clip.recording)?.clone();
            let (start, end) = self.stretch(clip.at, clip.length);
            Some(Playing {
                start,
                gain: Control::gain(&clip.gain_db, clip.at, &self.timeline),
                voice: Box::new(Clip::new(recording, start, end, samples(clip.skip))),
            })
        });
        voices.collect()
    }

    fn stretch(&self, at: Tick, length: Tick) -> (Sample, Sample) {
        let sample = |tick: Tick| samples(self.timeline.seconds(tick));
        (sample(at), sample(at + length))
    }

    /// Adds a strip after all that it gets sound from.
    fn strip(&mut self, parts: Parts<'_>, path: &str) {
        let effects: Vec<_> = parts
            .effects
            .iter()
            .enumerate()
            .filter_map(|(i, effect)| self.effect(effect, &format!("{path}.effects[{i}]")))
            .collect();
        let cables = self.cables.remove(parts.id).unwrap_or_default();

        // Sound can only be held back and never brought forward, so a strip has to wait
        // for the latest of all that it hears.
        let mut lag = cables
            .iter()
            .map(|cable| self.strips[cable.from].fader.lag)
            .max()
            .unwrap_or(0);
        let mut added = 0;
        for (effect, sidechain) in &effects {
            if let Some(from) = sidechain {
                lag = lag.max(self.strips[*from].fader.lag - added);
            }
            added += effect.latency();
        }

        let voices_end = parts.voices.iter().map(|playing| playing.voice.end());
        let cables_end = cables.iter().map(|cable| self.ends[cable.from]);
        let sound_ends = voices_end.chain(cables_end).max().unwrap_or(0);
        let tails: Sample = effects.iter().map(|(effect, _)| effect.tail()).sum();
        self.ends.push(sound_ends + tails);

        let wait_for = |from: usize, lag: Sample| Delay::new(lag - self.strips[from].fader.lag);
        let inputs = cables.into_iter().map(|Cable { from, gain }| Input {
            from,
            gain,
            wait: wait_for(from, lag),
        });
        let mut late = lag;
        let slots = effects.into_iter().map(|(effect, sidechain)| {
            let slot = Slot {
                lag: late,
                sidechain: sidechain.map(|from| Sidechain {
                    from,
                    wait: wait_for(from, late),
                }),
                effect,
            };
            late += slot.effect.latency();
            slot
        });
        let strip = Strip {
            id: parts.id.to_owned(),
            lag,
            waiting: parts.voices.into_iter(),
            playing: Vec::new(),
            inputs: inputs.collect(),
            effects: slots.collect(),
            fader: Fader {
                lag: late,
                gain: Control::gain(parts.gain_db, 0, &self.timeline),
                pan: Control::number(parts.pan, 0, &self.timeline),
            },
            before_fader: SILENCE,
            output: SILENCE,
            wait: Delay::new(0),
            aligned: SILENCE,
        };
        self.strips.push(strip);
    }

    /// Makes an effect, and finds the strip that it listens to.
    fn effect(
        &mut self,
        effect: &score::Effect,
        path: &str,
    ) -> Option<(Box<dyn Effect>, Option<usize>)> {
        let library = self.library;
        let make = library.effects.get(&effect.name);
        let make = self.known(make, library.effects.keys(), path)?;
        let sidechain = effect.sidechain.as_ref();
        let from = sidechain.and_then(|id| self.strips.iter().position(|strip| strip.id == *id));
        let mut settings = Settings::new(&effect.settings, from.is_some(), path, &self.timeline);
        let effect = make(&mut settings);
        self.problems.extend(settings.finish());
        Some((effect, from))
    }

    /// Reports an instrument or effect that the library doesn't have.
    fn known<T>(
        &mut self,
        found: Option<T>,
        names: impl Iterator<Item = &'a String>,
        path: &str,
    ) -> Option<T> {
        if found.is_none() {
            let names: Vec<_> = names.map(String::as_str).collect();
            self.problems.push(Problem {
                path: format!("{path}.name"),
                message: format!("isn't in the library, which has {}", names.join(", ")),
            });
        }
        found
    }

    /// Runs cables from the strip that was added last to where its sound goes.
    fn connect(&mut self, channel: &'a Channel) {
        let from = self.strips.len() - 1;
        let output = channel.output.as_deref().unwrap_or(MASTER);
        let sends = channel.sends.iter().map(|send| (&*send.to, &send.gain_db));
        for (to, gain_db) in iter::once((output, &Knob::Fixed(0.0))).chain(sends) {
            self.cables.entry(to).or_default().push(Cable {
                from,
                gain: Control::gain(gain_db, 0, &self.timeline),
            });
        }
    }

    fn finish(mut self) -> Renderer {
        // Whole blocks, so that the song can start at the start of one.
        let latest = self.strips.last().map_or(0, |master| master.fader.lag);
        let lead = (latest + BLOCK_TIME - 1) / BLOCK_TIME * BLOCK_TIME;
        for strip in &mut self.strips {
            strip.wait = Delay::new(lead - strip.fader.lag);
        }
        let song_ends = samples(self.timeline.seconds(self.score.length));
        let sound_ends = self.ends.last().copied().unwrap_or(0);
        let mut renderer = Renderer {
            strips: self.strips,
            now: 0,
            end: lead + song_ends.max(sound_ends),
        };
        while renderer.now < lead {
            renderer.render();
        }
        renderer
    }
}
