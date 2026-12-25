//! The order in which the tracks and buses of a song have to be mixed.

use crate::model::{Effect, MASTER, Score};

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

/// Something that a track or a bus takes sound from.
#[derive(Clone, Copy)]
struct Link<'a> {
    from: &'a str,
    to: &'a str,
}

/// Puts everything that makes sound in an order in which each comes after all that it
/// gets sound from. Without such an order, the ids of a loop are returned.
///
/// Ids that don't exist are left out, as they are a problem of their own.
pub(crate) fn mixing_order(score: &Score) -> Result<Vec<Source>, Vec<&str>> {
    let mut waiting: Vec<(Source, &str)> = sources(score).collect();
    let links = links(score);
    let mut order = Vec::with_capacity(waiting.len());
    while !waiting.is_empty() {
        let is_ready = |id: &str| {
            let mut needs = links.iter().filter(|link| link.to == id);
            !needs.any(|link| waiting.iter().any(|&(_, id)| id == link.from))
        };
        let (ready, rest): (Vec<_>, Vec<_>) = waiting.iter().partition(|(_, id)| is_ready(id));
        if ready.is_empty() {
            return Err(find_loop(&links, &waiting));
        }
        order.extend(ready.into_iter().map(|(source, _)| source));
        waiting = rest;
    }
    Ok(order)
}

/// Everything that makes sound, with its id.
pub(crate) fn sources(score: &Score) -> impl Iterator<Item = (Source, &str)> {
    let tracks = score.tracks.iter().enumerate();
    let audio_tracks = score.audio_tracks.iter().enumerate();
    let buses = score.buses.iter().enumerate();
    tracks
        .map(|(i, track)| (Source::Track(i), track.id.as_str()))
        .chain(audio_tracks.map(|(i, track)| (Source::AudioTrack(i), track.id.as_str())))
        .chain(buses.map(|(i, bus)| (Source::Bus(i), bus.id.as_str())))
}

/// Every way in which sound goes from one place to another.
fn links(score: &Score) -> Vec<Link<'_>> {
    let tracks = score.tracks.iter().map(|track| (&track.id, &track.channel));
    let audio_tracks = score
        .audio_tracks
        .iter()
        .map(|track| (&track.id, &track.channel));
    let buses = score.buses.iter().map(|bus| (&bus.id, &bus.channel));

    let mut links = heard_by(MASTER, &score.master.effects);
    for (id, channel) in tracks.chain(audio_tracks).chain(buses) {
        let sends = channel.sends.iter().map(|send| &send.to);
        links.extend(sends.chain(&channel.output).map(|to| Link { from: id, to }));
        links.extend(heard_by(id, &channel.effects));
    }
    links
}

fn heard_by<'a>(to: &'a str, effects: &'a [Effect]) -> Vec<Link<'a>> {
    let sidechains = effects
        .iter()
        .filter_map(|effect| effect.sidechain.as_ref());
    sidechains.map(|from| Link { from, to }).collect()
}

/// Follows the sound backwards until it comes past the same place again.
fn find_loop<'a>(links: &[Link<'a>], waiting: &[(Source, &'a str)]) -> Vec<&'a str> {
    let is_waiting = |id: &str| waiting.iter().any(|&(_, waiting)| waiting == id);
    let mut path = Vec::new();
    let mut next = waiting.first().map(|&(_, id)| id);
    while let Some(id) = next {
        if let Some(start) = path.iter().position(|&passed| passed == id) {
            path.drain(..start);
            break;
        }
        path.push(id);
        next = links
            .iter()
            .find(|link| link.to == id && is_waiting(link.from))
            .map(|link| link.from);
    }
    path.reverse();
    path
}
