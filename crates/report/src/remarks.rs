//! What is probably wrong with a song.
//!
//! Only what is a mistake in nearly every song is listed, so that an agent can trust it. The
//! limits are wide for that reason.

use std::fmt::{self, Display, Formatter};

use moonliner_score::{Effect, Knob, Note, Setting, ValidScore};
use schemars::JsonSchema;
use serde::Serialize;

use crate::{
    intent::{is_edge, is_lift, is_listened_to, is_main_part, is_moving},
    report::{Bar, Clearance, Kind, MUCH_IN_MONO, Part, Place, Report, Track, join},
    summary::{NOTHING_LEFT, number, tenth},
};

/// The loudness that platforms such as `YouTube` play videos at, in LUFS, and how far a song can be
/// from it.
const USUAL_LOUDNESS: f64 = -14.0;
const LOUDNESS_TOLERANCE: f64 = 3.0;

/// How far the master can turn a peak down before it flattens the drums, in decibels.
const PRESSED: f64 = 8.0;

/// A main part drowns if it is buried for more than this share of its time, in percent.
const DROWNED: f64 = 40.0;

/// It also drowns if it is never louder than this where others play, relative to the mix.
const FAINT: f64 = -15.0;

/// There is no telling how loud a main part is if its echoes come closer to it than this.
const CLOSE_ECHO: f64 = -6.0;

/// Any other track is as good as gone if it is buried for this share of its time, in percent, and
/// stands out by less than this in decibels.
const GONE: f64 = 95.0;
const DEEP: f64 = -23.0;

/// The most bars of a drop that are compared with as many before it, and how far back those can be.
const DROP: usize = 4;
const BEFORE_DROP: usize = 8;

/// In decibels, how much quieter a drop can be than what comes before it, how much if something is
/// new in it, and how much more bass counts as new. Many good choruses are as loud as their verse.
const QUIETER: f64 = 1.5;
const QUIETER_BUT_FULLER: f64 = 3.0;
const MORE_BASS: f64 = 2.0;

/// The longest usual silence at the end of a song, in seconds.
const SILENT_END: f64 = 3.0;

/// Two parts play the same notes if this share of them starts within this many ticks at the same
/// pitch, in any octave.
const SAME_NOTES: f64 = 0.8;
const SAME_START: u32 = 60;

/// Something that is probably wrong.
#[derive(Clone, Debug, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Remark {
    /// What kind of problem it is.
    pub problem: Problem,
    /// The track that it is about, unless it is about the whole mix.
    pub track: Option<String>,
    /// Where it is, or where it is worst.
    pub at: Vec<Place>,
    /// The number that shows it. The text says what it means.
    pub measured: Option<f64>,
    /// What is wrong, in words.
    pub text: String,
    /// What usually helps.
    pub advice: String,
}

/// A kind of problem.
#[derive(Clone, Copy, Debug, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Problem {
    /// A track has notes or clips, and makes no sound.
    Silent,
    /// A main part is buried under others, or much too quiet. A main part has a word such as
    /// `lead`, `melody` or `vocal` in its id, and none such as `backing` or `octave`.
    Drowned,
    /// Another track is buried so deep that it could be left out.
    Inaudible,
    /// The two sides of a main part cancel each other out on a single speaker.
    PartLostInMono,
    /// The mix goes over full level.
    OverFullLevel,
    /// The compressors and limiters of the master press the mix a lot.
    Pressed,
    /// The song is much quieter or louder than usual.
    Loudness,
    /// The two sides of the mix cancel each other out on a single speaker.
    LostInMono,
    /// A section that is called a drop, chorus, reveal, climax or refrain is quieter than what
    /// comes before it.
    NoLift,
    /// The song goes on after its last sound.
    SilentEnd,
}

impl Display for Remark {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.text, self.advice)
    }
}

/// Everything that is probably wrong with a song.
pub(crate) fn remarks(report: &Report, score: &ValidScore) -> Vec<Remark> {
    let tracks = || report.tracks.iter().filter(|track| track.kind != Kind::Bus);
    let main = || tracks().filter(|track| is_main_part(&track.id));
    let mut remarks: Vec<_> = tracks()
        .filter_map(|track| silent(report, score, track))
        .collect();
    remarks.extend(main().filter_map(|track| {
        let sections = sections_to_be_heard(report, score, track);
        buried(report, track, &sections).or_else(|| faint(report, track, &sections))
    }));
    remarks.extend(tracks().filter_map(|track| inaudible(report, track)));
    remarks.extend(main().filter_map(|track| part_lost_in_mono(report, track)));
    let mix = [
        over_full_level(report, score),
        pressed(report, score),
        loudness(report, score),
        lost_in_mono(report),
    ];
    remarks.extend(mix.into_iter().flatten());
    remarks.extend((1..report.sections.len()).filter_map(|section| no_lift(report, section)));
    remarks.extend(silent_end(report));
    remarks
}

fn silent(report: &Report, score: &ValidScore, track: &Track) -> Option<Remark> {
    let is_heard = track.sections.iter().any(|part| part.level.is_some());
    if is_listened_to(score, &track.id) || (is_heard && is_moving(score, &track.id)) {
        return None;
    }
    let at = report.stretches(track, |part| part.plays && part.level.is_none());
    (!at.is_empty()).then(|| Remark {
        problem: Problem::Silent,
        track: Some(track.id.clone()),
        measured: None,
        text: format!(
            "{} plays in {}, but makes no sound there.",
            track.id,
            list(&at)
        ),
        at,
        advice: "Look at its volume, that of its notes and of its bus, and at its effects."
            .to_owned(),
    })
}

/// The sections in which a main part has to be heard, and how clear it is there. Of several that
/// play the same, only the loudest has to be. There are none if its echoes may be what is heard.
fn sections_to_be_heard<'a>(
    report: &Report,
    score: &ValidScore,
    track: &'a Track,
) -> Vec<(usize, &'a Clearance)> {
    if track.echoes.is_some_and(|level| level > CLOSE_ECHO) {
        return Vec::new();
    }
    let same = report.tracks.iter().filter(|other| {
        let is_other = other.id != track.id && other.kind != Kind::Bus;
        is_other && is_main_part(&other.id) && same_notes(score, track, other)
    });
    let same: Vec<_> = same.collect();
    let sections = track
        .sections
        .iter()
        .enumerate()
        .filter(|&(section, part)| {
            let mut others = same.iter().map(|other| other.sections[section].level);
            !is_edge(&report.sections[section].name) && others.all(|other| other <= part.level)
        });
    let sections = sections.filter_map(|(section, part)| Some((section, part.clearance.as_ref()?)));
    sections.collect()
}

fn buried(report: &Report, track: &Track, sections: &[(usize, &Clearance)]) -> Option<Remark> {
    let worst = sections
        .iter()
        .max_by(|(_, one), (_, other)| one.buried.total_cmp(&other.buried));
    let (section, clearance) = worst.filter(|(_, clearance)| clearance.buried > DROWNED)?;
    let (id, at) = (&track.id, report.sections[*section].at);
    Some(Remark {
        problem: Problem::Drowned,
        track: Some(id.clone()),
        at: vec![at],
        measured: Some(clearance.level),
        text: format!(
            "{id} drowns in {at}. It is buried for {:.0} % of its time, {}.",
            clearance.buried,
            below(clearance)
        ),
        advice: "Turn it up, turn the others down, or move one of them to another octave."
            .to_owned(),
    })
}

/// Finds a main part that is far too quiet. Clear overtones can hide this from [`buried`].
fn faint(report: &Report, track: &Track, sections: &[(usize, &Clearance)]) -> Option<Remark> {
    let has_company = |section: usize| {
        let others = report.tracks.iter().filter(|other| other.id != track.id);
        let mut others = others.filter(|other| other.kind != Kind::Bus);
        others.any(|other| other.sections[section].plays)
    };
    let with_others = sections.iter().filter(|(section, _)| has_company(*section));
    let levels = with_others.map(|(_, clearance)| clearance.of_mix);
    let highest = levels
        .max_by(f64::total_cmp)
        .filter(|&level| level < FAINT)?;
    let (id, at) = (&track.id, report.stretches(track, |part| part.plays));
    Some(Remark {
        problem: Problem::Drowned,
        track: Some(id.clone()),
        measured: Some(highest),
        text: format!(
            "{id} is too quiet. Even while it sounds, it is {:.0} dB below the whole mix in {}.",
            -highest,
            list(&at)
        ),
        at,
        advice: "Turn it up, or turn the others down.".to_owned(),
    })
}

fn inaudible(report: &Report, track: &Track) -> Option<Remark> {
    let clearance = track.clearance.as_ref()?;
    let is_gone = clearance.buried >= GONE && clearance.level <= DEEP;
    if is_main_part(&track.id) || !is_gone {
        return None;
    }
    let (id, at) = (&track.id, report.stretches(track, |part| part.plays));
    Some(Remark {
        problem: Problem::Inaudible,
        track: Some(id.clone()),
        measured: Some(clearance.level),
        text: format!(
            "{id} can hardly be heard in {}. It is {}.",
            list(&at),
            below(clearance)
        ),
        at,
        advice: "Turn it up, play it where there is room for it, or leave it out.".to_owned(),
    })
}

fn part_lost_in_mono(report: &Report, track: &Track) -> Option<Remark> {
    track.clearance.as_ref()?;
    let amount = lost(track.mono_loss)?;
    let (id, at) = (&track.id, report.stretches(track, |part| part.plays));
    Some(Remark {
        problem: Problem::PartLostInMono,
        track: Some(id.clone()),
        at,
        measured: track.mono_loss,
        text: format!(
            "On a single speaker, such as that of a phone, {id} loses {amount}, because its sides \
             cancel each other out."
        ),
        advice: "Make it narrower.".to_owned(),
    })
}

fn over_full_level(report: &Report, score: &ValidScore) -> Option<Remark> {
    let peak = report.song.true_peak.filter(|&peak| peak > 0.0)?;
    let effects = &score.master.effects;
    let limiter = effects.iter().rposition(|effect| effect.name == "limiter");
    let gain_db = highest(&score.master.gain_db);
    let advice = if gain_db > 0.0 && peak <= gain_db {
        "Set the gainDb of the master to 0, because it comes after all effects."
    } else if gain_db > 0.0 {
        "Set the gainDb of the master to 0, because it comes after all effects, and put a limiter \
         at their end."
    } else {
        match limiter {
            None => "Put a limiter at the end of the master.",
            Some(last) if last + 1 < effects.len() => {
                "Move the limiter behind the other effects of the master."
            }
            Some(_) => "Set the ceilingDb of the limiter to -1.",
        }
    };
    Some(Remark {
        problem: Problem::OverFullLevel,
        track: None,
        at: report.everywhere(),
        measured: Some(peak),
        text: format!("The mix goes {peak:.1} dB over full level, and distorts when it is played."),
        advice: advice.to_owned(),
    })
}

fn pressed(report: &Report, score: &ValidScore) -> Option<Remark> {
    let pressed = report.song.pressed.filter(|pressed| pressed.by > PRESSED)?;
    let (by, at) = (pressed.by, pressed.at);
    let mut drums = report
        .tracks
        .iter()
        .filter(|track| track.kind == Kind::Drums);
    let harm = if drums.any(|track| track.clearance.is_some()) {
        "flattens the drums"
    } else {
        "takes the life out of loud notes"
    };
    let less = if limiter(score).is_some() {
        "turn down the gainDb of the limiter"
    } else {
        "raise the thresholdDb of the compressor"
    };
    Some(Remark {
        problem: Problem::Pressed,
        track: None,
        at: vec![at],
        measured: Some(by),
        text: format!(
            "The compressors and limiters of the master press a peak by {by:.1} dB in {at}. That \
             {harm}."
        ),
        advice: format!("Turn down what is loudest there, or {less}."),
    })
}

fn loudness(report: &Report, score: &ValidScore) -> Option<Remark> {
    let loudness = report.song.loudness?;
    let away = loudness - USUAL_LOUDNESS;
    if away.abs() <= LOUDNESS_TOLERANCE {
        return None;
    }
    let (more, advice) = if away > 0.0 {
        ("louder", too_loud(away, score))
    } else {
        ("quieter", too_quiet(away, report, score))
    };
    let away = away.abs();
    Some(Remark {
        problem: Problem::Loudness,
        track: None,
        at: report.everywhere(),
        measured: Some(loudness),
        text: format!(
            "The song has {loudness:.1} LUFS, {away:.0} dB {more} than videos usually are."
        ),
        advice: advice.to_owned(),
    })
}

fn too_loud(away: f64, score: &ValidScore) -> &'static str {
    let gain_db = highest(&score.master.gain_db);
    if gain_db > 0.0 && away - gain_db <= LOUDNESS_TOLERANCE {
        "Platforms turn it down, so nothing is won. Set the gainDb of the master to 0."
    } else if limiter(score).is_some() {
        "Platforms turn it down, so it only loses its punch. Turn down the gainDb of the limiter, \
         or all tracks."
    } else {
        "Platforms turn it down, so nothing is won. Turn down all tracks."
    }
}

fn too_quiet(away: f64, report: &Report, score: &ValidScore) -> &'static str {
    // What turns the song down is only to blame if the song would be fine without it.
    let explains = |lost: f64| lost > 0.0 && away + lost >= -LOUDNESS_TOLERANCE;
    let gain_db = highest(&score.master.gain_db);
    let pressed_by = report.song.pressed.map_or(0.0, |pressed| pressed.by);
    let ceiling_db = limiter(score).map_or(-1.0, |limiter| setting(limiter, "ceilingDb", -1.0));
    if explains(-gain_db) {
        "The gainDb of the master turns it down. Set it to 0."
    } else if explains(-1.0 - ceiling_db) && pressed_by > 1.0 {
        "The ceilingDb of the limiter holds it down. Set it to -1."
    } else if pressed_by > PRESSED {
        "The master already presses its peaks a lot, so more gain won't help. Turn down what has \
         the highest peaks, and turn up the rest."
    } else {
        "Turn up the gainDb of a limiter at the end of the master."
    }
}

/// The last limiter of the master.
fn limiter(score: &ValidScore) -> Option<&Effect> {
    let mut effects = score.master.effects.iter();
    effects.rfind(|effect| effect.name == "limiter")
}

/// The highest value that a setting has.
fn setting(effect: &Effect, name: &str, usual: f64) -> f64 {
    match effect.settings.get(name) {
        Some(Setting::Number(knob)) => highest(knob),
        _ => usual,
    }
}

fn highest(knob: &Knob) -> f64 {
    let corners = knob.corners(|value| value).into_iter();
    corners
        .map(|(_, value)| value)
        .fold(f64::NEG_INFINITY, f64::max)
}

fn lost_in_mono(report: &Report) -> Option<Remark> {
    let amount = lost(report.song.mono_loss)?;
    Some(Remark {
        problem: Problem::LostInMono,
        track: None,
        at: report.everywhere(),
        measured: report.song.mono_loss,
        text: format!(
            "On a single speaker, such as that of a phone, the song loses {amount}, because its \
             sides cancel each other out."
        ),
        advice: "Make the widest sounds narrower.".to_owned(),
    })
}

fn no_lift(report: &Report, section: usize) -> Option<Remark> {
    let lifts = |section: usize| is_lift(&report.sections[section].name);
    if !lifts(section) || lifts(section - 1) {
        return None;
    }
    let bars_of = |section: usize| {
        let [first, last] = report.sections[section].at.bars;
        let is_inside = move |bar: &&Bar| bar.at.bars[0] >= first && bar.at.bars[1] <= last;
        report.bars.iter().filter(is_inside)
    };
    let since = (0..section)
        .rfind(|&before| lifts(before))
        .map_or(0, |last| last + 1);
    let before: Vec<_> = (since..section).flat_map(bars_of).collect();
    let before = &before[before.len().saturating_sub(BEFORE_DROP)..];
    let drop: Vec<_> = bars_of(section).take(DROP.min(before.len())).collect();
    if drop.is_empty() {
        return None;
    }

    // The loudest bars in a row before it, as many as are compared of the drop.
    let level = |bars: &[&Bar], level: fn(&Bar) -> Option<f64>| {
        let powers = bars
            .iter()
            .filter_map(|&bar| level(bar))
            .map(|db| libm::exp10(db / 10.0));
        10.0 * libm::log10(powers.sum::<f64>() / number(bars.len()))
    };
    let highest = |of: fn(&Bar) -> Option<f64>| {
        let levels = before.windows(drop.len()).map(|bars| level(bars, of));
        levels.max_by(f64::total_cmp).unwrap_or(f64::NEG_INFINITY)
    };
    let (was, is) = (
        highest(|bar| bar.loudness),
        level(&drop, |bar| bar.loudness),
    );
    let more_bass = level(&drop, |bar| bar.low_end) - highest(|bar| bar.low_end);
    let most_tracks = |bars: &[&Bar]| bars.iter().map(|bar| bar.tracks).max();
    // A drop that is much emptier than what comes before it is meant to be.
    let is_bare = most_tracks(&drop).map(|tracks| 2 * tracks) <= most_tracks(before);
    let is_fuller = more_bass >= MORE_BASS || most_tracks(&drop) > most_tracks(before);
    let louder = is - was;
    let limit = if is_fuller {
        QUIETER_BUT_FULLER
    } else {
        QUIETER
    };
    if is_bare || louder >= -limit {
        return None;
    }
    let (name, at) = (&report.sections[section].name, report.sections[section].at);
    Some(Remark {
        problem: Problem::NoLift,
        track: None,
        at: vec![at],
        measured: Some(tenth(louder)),
        text: format!(
            "{name} in {at} doesn't lift the song. It starts with {is:.1} LUFS, after up to \
             {was:.1} before it."
        ),
        advice: "Take sound away before it, such as the bass and the drums, or add some to it."
            .to_owned(),
    })
}

fn silent_end(report: &Report) -> Option<Remark> {
    let (from, end) = (report.song.silent_from_seconds?, report.song.seconds);
    let first = report.bars.iter().find(|bar| bar.at.seconds[1] > from)?;
    let place = Place {
        bars: [first.at.bars[0], report.bars.last()?.at.bars[1]],
        seconds: [from, end],
    };
    (end - from > SILENT_END).then(|| Remark {
        problem: Problem::SilentEnd,
        track: None,
        at: vec![place],
        measured: Some(tenth(end - from)),
        text: format!(
            "The last sound is over at {from:.1} s, but the song goes on until {end:.1} s."
        ),
        advice: "Make the song shorter, or let something ring until its end.".to_owned(),
    })
}

/// How much is lost in mono, if it is a lot.
fn lost(loss: Option<f64>) -> Option<String> {
    let loss = loss.filter(|&loss| loss >= MUCH_IN_MONO)?;
    Some(if loss < NOTHING_LEFT {
        format!("{loss:.1} dB")
    } else {
        "everything".to_owned()
    })
}

/// How far a track is below the others, and what hides it.
fn below(clearance: &Clearance) -> String {
    let level = -clearance.level;
    let hider = clearance.hidden_by.as_deref().unwrap_or("others");
    format!("{level:.0} dB below everything else in its range and mostly under {hider}")
}

fn same_notes(score: &ValidScore, one: &Track, other: &Track) -> bool {
    let notes = |track: &Track| {
        let mut tracks = score.tracks.iter();
        tracks
            .find(|written| written.id == track.id)
            .map_or(&[][..], |track| &track.notes)
    };
    let (one, other) = (notes(one), notes(other));
    let is_same = |a: &Note, b: &Note| {
        let octaves = (a.pitch - b.pitch) / 12.0;
        a.at.abs_diff(b.at) <= SAME_START && (octaves - libm::round(octaves)).abs() < 0.01
    };
    let shared = one
        .iter()
        .filter(|note| other.iter().any(|other| is_same(note, other)));
    number(shared.count()) >= SAME_NOTES * number(one.len()) && !one.is_empty()
}

fn list(places: &[Place]) -> String {
    let places: Vec<_> = places.iter().map(Place::to_string).collect();
    places.join(" and ")
}

impl Report {
    fn everywhere(&self) -> Vec<Place> {
        let sections = self.sections.iter().map(|section| section.at);
        join(sections)
    }

    /// The sections in which this is true for a track, with those next to each other as one.
    fn stretches(&self, track: &Track, is_there: impl Fn(&Part) -> bool) -> Vec<Place> {
        let parts = track.sections.iter().zip(&self.sections);
        join(
            parts
                .filter(|(part, _)| is_there(part))
                .map(|(_, section)| section.at),
        )
    }
}
