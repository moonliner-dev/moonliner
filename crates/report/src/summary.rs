//! Turning what was heard into a report.

use moonliner_engine::SAMPLE_RATE;
use moonliner_meters::{BANDS, Ear, loudness, lufs, mono_loss, tone, true_peak};
use moonliner_score::{Source, Timeline, ValidScore};

use crate::{
    ears::{Heard, Moment, Piece},
    levels::Levels,
    master::Master,
    places::Stretch,
    remarks::remarks,
    report::{
        Bar, Clearance, Kind, Loudest, Part, Place, Pressed, Report, Section, Share, Song, Track,
        join,
    },
};

const SECOND: usize = SAMPLE_RATE as usize;

/// The level at which a sound counts as faded, which is -60 dB.
const FADED: f32 = 0.001;

/// A track whose power never gets higher than this can't be heard. It is -70 dB.
const SILENT: f64 = 1e-7;

/// The lowest level of a track that counts as playing in a bar, relative to the mix.
const PLAYING: f64 = -40.0;

/// Pieces that are long enough together for a whole wave of a deep bass, which is 43 milliseconds.
const WAVE: usize = 4;

pub(crate) fn write(score: &ValidScore, heard: &Heard) -> Report {
    let timeline = Timeline::new(score);
    let bars = Stretch::bars(score, &timeline);
    let sections = Stretch::sections(score, &timeline);
    let levels = Levels::new(heard);
    let mut report = Report {
        title: score.title.clone(),
        remarks: Vec::new(),
        song: song(score, heard, &timeline, &bars),
        tracks: tracks(score, heard, &levels, &sections),
        bars: bars
            .iter()
            .map(|at| bar(score, heard, &levels, at))
            .collect(),
        sections: sections.iter().map(|at| section(heard, at)).collect(),
    };
    report.remarks = remarks(&report, score);
    report
}

fn song(score: &ValidScore, heard: &Heard, timeline: &Timeline, bars: &[Stretch]) -> Song {
    let mix = &heard.mix;
    let last = mix
        .iter()
        .rposition(|frame| frame.iter().any(|sample| sample.abs() >= FADED));
    let measured = loudness(mix);
    let peaks = heard.pieces.iter().map(|piece| piece.peak_before);
    Song {
        seconds: tenth(timeline.seconds(score.length)),
        silent_from_seconds: last.map(|last| tenth(seconds(last + 1))),
        loudness: measured.integrated.map(tenth),
        loudest: measured
            .integrated
            .and_then(|average| loudest(&measured.short_term, average, bars)),
        true_peak: finite(true_peak(mix)),
        mono_loss: mono_loss(mix).and_then(finite),
        peak_before_master: finite(db(peaks.fold(0.0, f64::max))),
        over_full_level: over_full_level(heard, bars),
        pressed: Master::new(score, timeline).and_then(|master| pressed(heard, &master, bars)),
    }
}

/// Finds the loudest 3 seconds. The short-term levels come every 10 milliseconds.
fn loudest(short_term: &[f64], average: f64, bars: &[Stretch]) -> Option<Loudest> {
    let levels = short_term.iter().enumerate();
    let (first, level) = levels.max_by(|(_, one), (_, other)| one.total_cmp(other))?;
    let start = first * SECOND / 100;
    Some(Loudest {
        above: tenth(level - average),
        at: between(bars, start, start + 3 * SECOND)?,
    })
}

/// The bars in which samples go over full level before the master.
fn over_full_level(heard: &Heard, bars: &[Stretch]) -> Vec<Place> {
    let is_over = |bar: &&Stretch| {
        let mut pieces = bar.of(&heard.pieces, Piece::FRAMES).iter();
        pieces.any(|piece| piece.peak_before > 1.0)
    };
    join(bars.iter().filter(is_over).map(|bar| bar.place))
}

/// Finds the peak that the compressors and limiters of the master turn down most.
fn pressed(heard: &Heard, master: &Master, bars: &[Stretch]) -> Option<Pressed> {
    let waves = heard.pieces.chunks(WAVE).zip(1..);
    let pressed = waves.filter_map(|(pieces, count)| {
        let end = count * WAVE * Piece::FRAMES;
        let highest = |peak: fn(&Piece) -> f64| pieces.iter().map(peak).fold(0.0, f64::max);
        let before = highest(|piece| piece.peak_before);
        let gain = db(highest(|piece| piece.peak) / before);
        let is_heard = before >= f64::from(FADED) && gain.is_finite();
        is_heard.then(|| (end, master.gain_db(seconds(end)) - gain))
    });
    let (end, by) = pressed.max_by(|(_, one), (_, other)| one.total_cmp(other))?;
    let (by, at) = (tenth(by), between(bars, end, end)?);
    (by > 0.0).then_some(Pressed { by, at })
}

fn section(heard: &Heard, at: &Stretch) -> Section {
    let tone = tone(at.of(&heard.mix, 1));
    let moments = at.of(&heard.moments, Ear::STEP).iter();
    let music: f64 = moments.clone().map(|moment| moment.music_mids).sum();
    let mix: f64 = moments.map(|moment| moment.mix).sum();
    Section {
        name: at.name.clone(),
        at: at.place,
        loudness: loudness_of(heard, at),
        music_mids: finite(10.0 * libm::log10(music / mix)),
        tone: tone.map_or(Vec::new(), |levels| {
            let shares = BANDS.iter().zip(levels);
            shares
                .map(|(band, level)| Share {
                    range: band.name,
                    level: finite(level),
                })
                .collect()
        }),
    }
}

fn tracks(score: &ValidScore, heard: &Heard, levels: &Levels, sections: &[Stretch]) -> Vec<Track> {
    let strips = heard.mixer.strips();
    let mut order: Vec<_> = (0..strips.len()).collect();
    order.sort_by_key(|&strip| match strips[strip].source {
        Source::Track(i) => (0, i),
        Source::AudioTrack(i) => (1, i),
        Source::Bus(i) => (2, i),
    });
    let track = |strip: usize| {
        let (source, kind) = (strips[strip].source, strips[strip].kind);
        let sounds = sounds(score, source);
        let of = |moments| {
            let is_track = kind != Kind::Bus;
            is_track.then(|| clearance(heard, moments, strip)).flatten()
        };
        let part = |at: &Stretch| {
            let plays = sounds.iter().any(|&(start, length)| at.has(start, length));
            let level = level(levels, at, strip);
            let moments = at.of(&heard.moments, Ear::STEP);
            Part {
                plays,
                level,
                clearance: level.filter(|_| plays).and_then(|_| of(moments)),
            }
        };
        let parts: Vec<_> = sections.iter().map(part).collect();
        let is_heard = parts.iter().any(|part| part.level.is_some());
        Track {
            id: strips[strip].id.clone(),
            kind,
            clearance: is_heard.then(|| of(&heard.moments)).flatten(),
            mono_loss: is_heard.then(|| mono_loss_of(heard, strip)).flatten(),
            sections: parts,
        }
    };
    order.into_iter().map(track).collect()
}

/// When each note or clip of a track starts, and its length, in ticks.
fn sounds(score: &ValidScore, source: Source) -> Vec<(u32, u32)> {
    match source {
        Source::Track(i) => {
            let notes = score.tracks[i].notes.iter();
            notes.map(|note| (note.at, note.length)).collect()
        }
        Source::AudioTrack(i) => {
            let clips = score.audio_tracks[i].clips.iter();
            clips.map(|clip| (clip.at, clip.length)).collect()
        }
        Source::Bus(_) => Vec::new(),
    }
}

/// The level of a strip relative to the mix, if there is anything to hear.
fn level(levels: &Levels, at: &Stretch, strip: usize) -> Option<f64> {
    let powers = at.of(&levels.strips[strip], Piece::FRAMES);
    // The start of the first piece can still belong to what came before.
    let highest = powers.iter().skip(1).copied().fold(0.0, f64::max);
    let sum: f64 = at.of(&levels.sum, Piece::FRAMES).iter().sum();
    let level = finite(10.0 * libm::log10(powers.iter().sum::<f64>() / sum));
    level.filter(|_| highest > SILENT)
}

/// What a strip loses in mono, there or on a bus that it goes through.
fn mono_loss_of(heard: &Heard, strip: usize) -> Option<f64> {
    let losses = heard.mixer.way(strip).map(|strip| {
        let [energy, in_mono] = heard.in_mono[strip];
        10.0 * libm::log10(energy / in_mono)
    });
    losses.max_by(f64::total_cmp).and_then(finite)
}

fn clearance(heard: &Heard, moments: &[Moment], strip: usize) -> Option<Clearance> {
    let strips = heard.mixer.strips();
    let (mut sum, mut buried, mut weights) = (0.0, 0.0, 0.0);
    let mut hidden_by = vec![0.0; strips.len()];
    let sounds = moments.iter().map(|moment| &moment.sounds[strip]);
    for sound in sounds.flatten() {
        // By its power, only the loudest moments of a track would count.
        let weight = sound.power.sqrt();
        sum += weight * sound.clearance;
        weights += weight;
        if sound.is_buried() {
            buried += weight;
        }
        if let Some(other) = sound.hidden_by {
            hidden_by[other] += weight;
        }
    }
    let hiders = strips.iter().zip(&hidden_by);
    let hider = hiders.max_by(|(_, one), (_, other)| one.total_cmp(other));
    let hider = hider.filter(|&(_, &weight)| weight > 0.0);
    (weights > 0.0).then(|| Clearance {
        level: tenth(sum / weights),
        buried: tenth(100.0 * buried / weights),
        hidden_by: hider.map(|(strip, _)| strip.id.clone()),
    })
}

fn bar(score: &ValidScore, heard: &Heard, levels: &Levels, at: &Stretch) -> Bar {
    let strips = heard.mixer.strips().iter().enumerate();
    let tracks = strips.filter(|(_, strip)| strip.kind != Kind::Bus);
    let starts = tracks
        .clone()
        .flat_map(|(_, strip)| sounds(score, strip.source));
    let notes = starts.filter(|&(start, _)| at.starts(start)).count();

    let is_heard = |strip| level(levels, at, strip).is_some_and(|level| level > PLAYING);
    let heard_tracks: Vec<_> = tracks.filter(|&(i, _)| is_heard(i)).collect();
    let music = heard_tracks
        .iter()
        .filter(|(_, strip)| strip.kind == Kind::Music);
    let tune = music.filter_map(|(_, strip)| match strip.source {
        Source::Track(i) => Some(&score.tracks[i].notes),
        _ => None,
    });
    let tune = tune.flatten().filter(|note| at.has(note.at, note.length));

    let low_end = at.of(&levels.low_end, Piece::FRAMES);
    Bar {
        at: at.place,
        loudness: loudness_of(heard, at),
        low_end: finite(lufs(low_end.iter().sum::<f64>() / number(low_end.len()))),
        notes,
        highest_pitch: tune.map(|note| note.pitch).max_by(f64::total_cmp),
        tracks: heard_tracks.len(),
    }
}

fn loudness_of(heard: &Heard, at: &Stretch) -> Option<f64> {
    let pieces = at.of(&heard.pieces, Piece::FRAMES);
    let energy: f64 = pieces.iter().map(|piece| piece.loudness).sum();
    finite(lufs(energy / number(pieces.len() * Piece::FRAMES)))
}

/// The bars from one sample to another. What comes after the song counts for its last bar.
fn between(bars: &[Stretch], start: usize, end: usize) -> Option<Place> {
    let find = |sample| bars.iter().find(|bar| bar.contains(sample)).or(bars.last());
    let (first, last) = (find(start)?.place, find(end)?.place);
    Some(Place {
        bars: [first.bars[0], last.bars[1]],
        seconds: [start, end].map(|sample| tenth(seconds(sample))),
    })
}

fn db(level: f64) -> f64 {
    20.0 * libm::log10(level)
}

pub(crate) fn seconds(sample: usize) -> f64 {
    number(sample) / f64::from(SAMPLE_RATE)
}

/// Rounds a number that there is, to a tenth.
fn finite(number: f64) -> Option<f64> {
    number.is_finite().then(|| tenth(number))
}

/// Adding 0 turns -0 into 0.
pub(crate) fn tenth(number: f64) -> f64 {
    libm::round(number * 10.0) / 10.0 + 0.0
}

#[expect(
    clippy::cast_precision_loss,
    reason = "nothing here is counted up to the 53 bits that are exact"
)]
pub(crate) fn number(count: usize) -> f64 {
    count as f64
}
