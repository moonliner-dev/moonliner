//! The order in which the tracks and buses of a song have to be mixed.

use crate::model::{Channel, Effect, MASTER, Score};

/// A track, an audio track or a bus, by its place in the score.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Source {
    /// One of `tracks`.
    Track(usize),
    /// One of `audioTracks`.
    AudioTrack(usize),
    /// One of `buses`.
    Bus(usize),
}

impl Source {
    /// Everything in a score that makes sound.
    pub(crate) fn all(score: &Score) -> impl Iterator<Item = Self> {
        let tracks = (0..score.tracks.len()).map(Self::Track);
        let audio_tracks = (0..score.audio_tracks.len()).map(Self::AudioTrack);
        let buses = (0..score.buses.len()).map(Self::Bus);
        tracks.chain(audio_tracks).chain(buses)
    }

    /// Its id.
    ///
    /// # Panics
    ///
    /// Panics if the source is from another score, like the next function.
    #[must_use]
    pub fn id(self, score: &Score) -> &str {
        match self {
            Self::Track(i) => &score.tracks[i].id,
            Self::AudioTrack(i) => &score.audio_tracks[i].id,
            Self::Bus(i) => &score.buses[i].id,
        }
    }

    /// Where its sound goes.
    ///
    /// # Panics
    ///
    /// Panics if the source is from another score.
    #[must_use]
    pub fn channel(self, score: &Score) -> &Channel {
        match self {
            Self::Track(i) => &score.tracks[i].channel,
            Self::AudioTrack(i) => &score.audio_tracks[i].channel,
            Self::Bus(i) => &score.buses[i].channel,
        }
    }

    /// Where it is in the score and its id, such as `tracks[0] (violins)`.
    ///
    /// # Panics
    ///
    /// Panics if the source is from another score.
    #[must_use]
    pub fn path(self, score: &Score) -> String {
        let (list, i) = match self {
            Self::Track(i) => ("tracks", i),
            Self::AudioTrack(i) => ("audioTracks", i),
            Self::Bus(i) => ("buses", i),
        };
        format!("{list}[{i}] ({})", self.id(score))
    }
}

/// Sound that goes from one id to another.
#[derive(Clone, Copy)]
struct Link<'a> {
    from: &'a str,
    to: &'a str,
}

/// Puts everything that makes sound in an order in which each comes after all that it
/// gets sound from. If the sound goes around in a loop, there is no such order, and what the
/// loop consists of is returned.
///
/// Ids that don't exist are left out, as they are a problem of their own.
pub(crate) fn mixing_order(score: &Score) -> Result<Vec<Source>, Vec<Source>> {
    let links = links(score);
    let mut waiting: Vec<Source> = Source::all(score).collect();
    let mut order = Vec::with_capacity(waiting.len());
    while !waiting.is_empty() {
        let (ready, rest): (Vec<_>, Vec<_>) = waiting
            .iter()
            .partition(|source| heard_by(**source, score, &links, &waiting).is_none());
        if ready.is_empty() {
            return Err(find_loop(score, &links, &waiting));
        }
        order.extend(ready);
        waiting = rest;
    }
    Ok(order)
}

/// Every way in which sound goes from one place to another.
fn links(score: &Score) -> Vec<Link<'_>> {
    let mut links = listens(&score.master.effects, MASTER);
    for source in Source::all(score) {
        let (id, channel) = (source.id(score), source.channel(score));
        let sends = channel.sends.iter().map(|send| &send.to);
        let targets = sends.chain(&channel.output);
        links.extend(targets.map(|to| Link { from: id, to }));
        links.extend(listens(&channel.effects, id));
    }
    links
}

/// What the effects at `to` listen to.
fn listens<'a>(effects: &'a [Effect], to: &'a str) -> Vec<Link<'a>> {
    let sidechains = effects
        .iter()
        .filter_map(|effect| effect.sidechain.as_ref());
    sidechains.map(|from| Link { from, to }).collect()
}

/// The first of some sources that this one gets sound from.
fn heard_by(
    source: Source,
    score: &Score,
    links: &[Link<'_>],
    others: &[Source],
) -> Option<Source> {
    let id = source.id(score);
    let mut heard = links.iter().filter(|link| link.to == id);
    heard.find_map(|link| {
        let mut others = others.iter().copied();
        others.find(|other| other.id(score) == link.from)
    })
}

/// Follows the sound backwards until it comes past the same place again. Every source must
/// get sound from another one.
fn find_loop(score: &Score, links: &[Link<'_>], sources: &[Source]) -> Vec<Source> {
    let mut path = Vec::new();
    let mut next = sources.first().copied();
    while let Some(source) = next {
        if let Some(start) = path.iter().position(|&passed| passed == source) {
            path.drain(..start);
            break;
        }
        path.push(source);
        next = heard_by(source, score, links, sources);
    }
    path.reverse();
    path
}
