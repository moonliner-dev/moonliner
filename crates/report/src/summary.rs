//! Turning what was heard into a report.

use moonliner_engine::SAMPLE_RATE;
use moonliner_meters::{BANDS, Ear, loudness, lufs, mono_loss, tone, true_peak};
use moonliner_score::{Source, Timeline, ValidScore};

use crate::{
    ducking::dips,
    ears::{Heard, Moment, Piece},
    levels::Levels,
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

/// The loss in mono that stands for all that are higher, in decibels.
pub(crate) const NOTHING_LEFT: f64 = 100.0;

/// Pieces in which a balance is measured, which are 0.17 seconds together.
const BALANCE: usize = 16;

/// The largest difference between two sides that counts, in decibels.
const ONE_SIDED: f64 = 30.0;

/// Writes a report. `pressed` is what the master takes away until some samples.
pub(crate) fn write(score: &ValidScore, heard: &Heard, pressed: &[(usize, f64)]) -> Report {
    let timeline = Timeline::new(score);
    let bars = Stretch::bars(score, &timeline);
    let sections = Stretch::sections(score, &timeline);
    let levels = Levels::new(heard);
    let mut report = Report {
        title: score.title.clone(),
        remarks: Vec::new(),
        song: song(timeline.seconds(score.length), heard, pressed, &bars),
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

fn song(length: f64, heard: &Heard, pressed: &[(usize, f64)], bars: &[Stretch]) -> Song {
    let mix = &heard.mix;
    let last = mix
        .iter()
        .rposition(|frame| frame.iter().any(|sample| sample.abs() >= FADED));
    let measured = loudness(mix);
    let peaks = heard.pieces.iter().map(|piece| piece.peak_before);
    Song {
        seconds: tenth(length),
        silent_from_seconds: last.map(|last| tenth(seconds(last + 1))),
        loudness: measured.integrated.map(tenth),
        loudest: measured
            .integrated
            .and_then(|average| loudest(&measured.short_term, average, bars)),
        true_peak: finite(true_peak(mix)),
        mono_loss: mono_loss(mix).map(|loss| tenth(loss.min(NOTHING_LEFT))),
        peak_before_master: finite(db(peaks.fold(0.0, f64::max))),
        over_full_level: over_full_level(heard, bars),
        pressed: most_pressed(pressed, bars),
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

fn most_pressed(pressed: &[(usize, f64)], bars: &[Stretch]) -> Option<Pressed> {
    let most = pressed
        .iter()
        .max_by(|(_, one), (_, other)| one.total_cmp(other));
    let &(end, by) = most?;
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
            let level = level(levels, at, strip);
            let plays = sounds.iter().any(|&(start, length)| {
                at.has_start(start, length) || (level.is_some() && at.has(start, length))
            });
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
            mono_loss: is_heard.then(|| mono_loss_of(heard, strip)),
            ducked: ducked(heard, strip),
            sways: sways(heard, strip).filter(|_| is_heard),
            echoes: echoes(heard, strip),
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

/// What a strip loses in mono, there and through the effects of the buses that it goes through.
/// What a bus loses because of the other sounds that go into it isn't the fault of this one.
fn mono_loss_of(heard: &Heard, strip: usize) -> f64 {
    let loss = |[energy, in_mono]: [f64; 2]| {
        let loss = 10.0 * libm::log10(energy / in_mono);
        loss.min(NOTHING_LEFT)
    };
    let own = loss(heard.in_mono[strip]);
    let buses = heard.mixer.way(strip).skip(1);
    let added = buses.map(|bus| loss(heard.in_mono[bus]) - loss(heard.inputs_in_mono[bus]));
    let added = added.filter(|added| *added > 0.0).sum::<f64>();
    tenth((own + added).min(NOTHING_LEFT))
}

/// How far a strip is pushed down at the hit in the middle, once all hits are sorted.
fn ducked(heard: &Heard, strip: usize) -> Option<f64> {
    let way: Vec<_> = heard.mixer.way(strip).collect();
    let pieces = heard.pieces.iter();
    let gains = pieces.map(|piece| way.iter().map(|&strip| piece.ducking[strip]).sum());
    let gains: Vec<f64> = gains.collect();
    // Nobody hears that a sound is pushed down while it rests.
    let is_heard = |piece: &Piece| {
        let energy: f64 = piece.sides[strip].iter().sum();
        energy / number(Piece::FRAMES) > SILENT
    };
    let dips = dips(&gains).into_iter();
    let heard_dips = dips.filter(|dip| heard.pieces[dip.start..dip.end].iter().any(is_heard));
    let mut depths: Vec<f64> = heard_dips.map(|dip| dip.depth).collect();
    depths.sort_by(f64::total_cmp);
    depths.get(depths.len() / 2).copied().map(tenth)
}

/// How far the balance of a strip swings, without the most extreme tenth of its time.
fn sways(heard: &Heard, strip: usize) -> Option<f64> {
    let moments = heard.pieces.chunks(BALANCE).map(|pieces| {
        let sides = pieces.iter().map(|piece| piece.sides[strip]);
        sides.fold([0.0; 2], |sum, side| [sum[0] + side[0], sum[1] + side[1]])
    });
    let moments = moments.filter(|[left, right]| left + right > 0.0);
    let mut balances: Vec<(f64, f64)> = moments
        .map(|[left, right]| {
            let balance = 10.0 * libm::log10(left / right);
            // The quiet end of a sound counts less.
            (balance.clamp(-ONE_SIDED, ONE_SIDED), (left + right).sqrt())
        })
        .collect();
    balances.sort_by(|(one, _), (other, _)| one.total_cmp(other));
    let all: f64 = balances.iter().map(|(_, weight)| weight).sum();
    let at = |share: f64| {
        let sums = balances.iter().scan(0.0, |sum, &(balance, weight)| {
            *sum += weight;
            Some((*sum, balance))
        });
        let mut reached = sums.filter(|(sum, _)| *sum >= share * all);
        reached.next().map(|(_, balance)| balance)
    };
    Some(tenth((at(0.95)? - at(0.05)?) / 2.0))
}

/// How loud the copies of a strip come out of its echoes, compared to itself.
fn echoes(heard: &Heard, strip: usize) -> Option<f64> {
    let strips = heard.mixer.strips();
    let shares = heard.mixer.way(strip).map(|from| {
        let copies = heard.sent[from].iter().enumerate();
        let echoes = copies.filter(|&(bus, sent)| strips[bus].is_echo && *sent > 0.0);
        let come_out = echoes.map(|(bus, sent)| {
            // An echo makes the same of all that goes into it.
            sent * heard.in_mono[bus][0] / heard.inputs_in_mono[bus][0]
        });
        come_out.sum::<f64>() / heard.in_mono[from][0]
    });
    finite(10.0 * libm::log10(shares.filter(|share| share.is_finite()).sum()))
}

fn clearance(heard: &Heard, moments: &[Moment], strip: usize) -> Option<Clearance> {
    let strips = heard.mixer.strips();
    let (mut sum, mut buried, mut weights) = (0.0, 0.0, 0.0);
    let (mut own, mut mix) = (0.0, 0.0);
    let mut hidden_by = vec![0.0; strips.len()];
    for moment in moments {
        let Some(sound) = &moment.sounds[strip] else {
            continue;
        };
        // By its power, only the loudest moments of a track would count.
        let weight = sound.power.sqrt();
        sum += weight * sound.clearance;
        own += weight * sound.power;
        mix += weight * moment.power;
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
        of_mix: tenth(10.0 * libm::log10(own / mix)),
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

    // A sound that only rings on from the bar before doesn't make this one any fuller.
    let is_heard = |strip: usize, source| {
        let mut sounds = sounds(score, source).into_iter();
        sounds.any(|(start, length)| at.has(start, length))
            && level(levels, at, strip).is_some_and(|level| level > PLAYING)
    };
    let heard_tracks: Vec<_> = tracks
        .filter(|(i, strip)| is_heard(*i, strip.source))
        .collect();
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

pub(crate) fn db(level: f64) -> f64 {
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
