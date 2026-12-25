//! Playing pieces of a song a second time, to see what single effects do.
//!
//! The sound of a track says what comes out of its effects, but not what went in. A song that has
//! nothing but the effects in question, and what they listen to, tells both.

use moonliner_engine::{Library, Recording, Recordings, Renderer};
use moonliner_score::{
    self as score, AudioTrack, Channel, Clip, Effect, Knob, Master, Problems, Score, ValidScore,
};

/// A song that plays a single recording, and whatever some effects listen to.
pub(crate) struct Replay<'a> {
    song: Score,
    library: &'a Library,
    recordings: Recordings,
    /// Longer than any id of the song, so that it is free with anything behind it.
    id: String,
}

impl<'a> Replay<'a> {
    /// Leaves nothing of a song but the sounds that these effects need.
    pub(crate) fn new<'b>(
        score: &ValidScore,
        library: &'a Library,
        recordings: &Recordings,
        recording: Recording,
        effects: impl Iterator<Item = &'b Effect>,
    ) -> Self {
        let mut song = Score::clone(score);
        song.master = Master::default();
        let ids = score
            .mixing_order()
            .into_iter()
            .map(|source| source.id(score));
        let recorded = score.recordings.iter().map(|recording| &*recording.id);
        let longest = ids.chain(recorded).max_by_key(|id| id.len());
        let id = format!("{}-r", longest.unwrap_or_default());

        let mut needed: Vec<String> = effects
            .filter_map(|effect| effect.sidechain.clone())
            .collect();
        // A sound comes before all that it goes into, so that one way backwards finds everything.
        for source in score.mixing_order().into_iter().rev() {
            let (id, channel) = (source.id(score), source.channel(score));
            let mut sends = channel.sends.iter().map(|send| &send.to);
            let is_needed = |id: &String| needed.contains(id);
            let goes_there = channel.output.as_ref().is_some_and(is_needed) || sends.any(is_needed);
            if goes_there {
                needed.push(id.to_owned());
            }
            if needed.iter().any(|needed| needed == id) {
                let effects = channel.effects.iter();
                needed.extend(effects.filter_map(|effect| effect.sidechain.clone()));
            }
        }
        let cut = |channel: &mut Channel| {
            channel.sends.retain(|send| needed.contains(&send.to));
            channel.output = channel.output.take().filter(|bus| needed.contains(bus));
        };
        song.tracks.retain(|track| needed.contains(&track.id));
        song.audio_tracks.retain(|track| needed.contains(&track.id));
        song.buses.retain(|bus| needed.contains(&bus.id));
        let tracks = song.tracks.iter_mut().map(|track| &mut track.channel);
        let audio_tracks = song.audio_tracks.iter_mut().map(|track| &mut track.channel);
        let buses = song.buses.iter_mut().map(|bus| &mut bus.channel);
        tracks.chain(audio_tracks).chain(buses).for_each(cut);

        let mut recordings = recordings.clone();
        recordings.insert(id.clone(), recording);
        song.recordings.push(score::Recording {
            id: id.clone(),
            file: id.clone(),
        });
        Self {
            song,
            library,
            recordings,
            id,
        }
    }

    /// Plays the recording through some effects, and returns the id of what comes out.
    pub(crate) fn play(&mut self, effects: Vec<Effect>, output: Option<String>) -> String {
        let id = format!("{}{}", self.id, self.song.audio_tracks.len());
        self.song.audio_tracks.push(AudioTrack {
            id: id.clone(),
            clips: vec![Clip {
                at: 0,
                length: self.song.length,
                recording: self.id.clone(),
                skip_seconds: 0.0,
                gain_db: Knob::default(),
            }],
            channel: Channel {
                effects,
                output,
                ..Channel::default()
            },
        });
        id
    }

    /// Adds a bus with a single effect, and returns its id.
    pub(crate) fn bus(&mut self, effect: Effect, output: Option<String>) -> String {
        let id = format!("{}-{}", self.id, self.song.buses.len());
        self.song.buses.push(score::Bus {
            id: id.clone(),
            channel: Channel {
                effects: vec![effect],
                output,
                ..Channel::default()
            },
        });
        id
    }

    pub(crate) fn renderer(self) -> Result<Renderer, Problems> {
        let song = ValidScore::try_from(self.song).expect("a part of a valid score is valid");
        Renderer::new(&song, self.library, &self.recordings)
    }
}
