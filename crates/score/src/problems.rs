//! Checking the values in a score.
//!
//! The checks list every wrong value, not only the first. Agents fix what they are
//! told about, so they need the whole list at once.

use std::{collections::HashSet, fmt, ops::RangeInclusive, sync::LazyLock};

use regex_lite::Regex;

use crate::{
    VERSION,
    closest::closest,
    knob::{Curve, Ease, Knob, Setting},
    model::{
        BEND, BPM, Channel, Clip, Effect, GAIN_DB, ID, MASTER, MAX_SECONDS, METER_BEATS,
        METER_UNITS, Meter, NAME, Note, PAN, PITCH, Score, Tick, VELOCITY,
    },
    routing::{Source, mixing_order},
    timeline::duration,
};

/// One thing that is wrong with a score.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Problem {
    /// Where the problem is, such as `tracks[0] (violins).notes[3].pitch`.
    pub path: String,
    /// What is wrong, and what is allowed instead.
    pub message: String,
}

/// Everything that is wrong with a score.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Problems(pub Vec<Problem>);

/// The most problems, or known names, that a message lists.
pub(crate) const MAX_LISTED: usize = 20;

impl std::error::Error for Problems {}

impl fmt::Display for Problems {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self(problems) = self;
        write!(f, "the score has {} problem(s):", problems.len())?;
        for problem in problems.iter().take(MAX_LISTED) {
            write!(f, "\n- {problem}")?;
        }
        if problems.len() > MAX_LISTED {
            write!(f, "\nand {} more", problems.len() - MAX_LISTED)?;
        }
        Ok(())
    }
}

impl Problem {
    /// The problem with a name that stands for nothing. `kind` says what it should be, such
    /// as `buses`. If there are too many known names to list, the closest one is suggested.
    #[must_use]
    pub fn unknown(path: String, name: &str, kind: &str, known: &[&str]) -> Self {
        let message = if known.is_empty() {
            format!("is \"{name}\", but there are no {kind}")
        } else {
            let listed = known[..known.len().min(MAX_LISTED)].join(", ");
            // The one that was meant may not be in the list.
            let more = known.len().saturating_sub(MAX_LISTED);
            let more = closest(name, known)
                .filter(|_| more > 0)
                .map_or(String::new(), |closest| {
                    format!(" and {more} more. The closest is {closest}")
                });
            format!("is \"{name}\", but must be one of the {kind}: {listed}{more}")
        };
        Self { path, message }
    }

    /// The problem with a value that isn't in a range, unless it is.
    pub fn out_of_range<T: PartialOrd + fmt::Display>(
        value: &T,
        range: &RangeInclusive<T>,
        path: impl FnOnce() -> String,
    ) -> Option<Self> {
        (!range.contains(value)).then(|| Self {
            path: path(),
            message: format!(
                "is {value}, but must be from {} to {}",
                range.start(),
                range.end()
            ),
        })
    }
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.path, self.message)
    }
}

impl Score {
    /// Lists every value that is wrong. The list is empty if the score is valid.
    #[must_use]
    pub fn problems(&self) -> Vec<Problem> {
        let mut checker = Checker::new(self);
        checker.time(self);
        checker.names(self);
        checker.routing(self);
        checker.tracks(self);
        checker.audio_tracks(self);
        for source in Source::all(self) {
            checker.channel(
                source.channel(self),
                &format!("{}.channel", source.path(self)),
            );
        }
        checker.effects(&self.master.effects, "master");
        checker.song_knob(&self.master.gain_db, &GAIN_DB, "master.gainDb");
        checker.problems
    }
}

struct Checker<'a> {
    problems: Vec<Problem>,
    /// Where the song ends.
    length: Tick,
    recordings: Vec<&'a str>,
    /// The ids of all tracks and buses.
    sources: Vec<&'a str>,
    buses: Vec<&'a str>,
}

impl<'a> Checker<'a> {
    fn new(score: &'a Score) -> Self {
        Self {
            problems: Vec::new(),
            // With no length, everything would seem to come after the end.
            length: if score.length > 0 {
                score.length
            } else {
                Tick::MAX
            },
            recordings: score.recordings.iter().map(|r| r.id.as_str()).collect(),
            sources: Source::all(score).map(|source| source.id(score)).collect(),
            buses: score.buses.iter().map(|bus| bus.id.as_str()).collect(),
        }
    }

    /// Notes the problem if a check failed. A long score has millions of checks, so
    /// the path is only written out when it is needed.
    fn require(&mut self, ok: bool, path: impl FnOnce() -> String, message: &str) {
        if !ok {
            self.problems.push(Problem {
                path: path(),
                message: message.to_owned(),
            });
        }
    }

    fn in_range<T: Copy + PartialOrd + fmt::Display>(
        &mut self,
        value: T,
        range: &RangeInclusive<T>,
        path: impl FnOnce() -> String,
    ) {
        self.problems
            .extend(Problem::out_of_range(&value, range, path));
    }

    fn time(&mut self, score: &Score) {
        self.require(
            score.version == VERSION,
            || "version".to_owned(),
            &format!("must be {VERSION}"),
        );
        let problems_before = self.problems.len();
        self.require(
            score.length > 0,
            || "length".to_owned(),
            "must be at least 1",
        );
        self.song_knob(&score.tempo, &BPM, "tempo");
        // The duration means nothing if the length or the tempo is wrong.
        if self.problems.len() == problems_before {
            // Rounding can put a song of exactly an hour a hair over it.
            let seconds = duration(&score.tempo, score.length) - 1e-6;
            self.require(
                seconds <= MAX_SECONDS,
                || "length".to_owned(),
                &format!(
                    "makes the song last {} seconds at this tempo, but {MAX_SECONDS} is the most",
                    seconds.ceil()
                ),
            );
        }

        self.meter(&score.meter);
        let sections: Vec<_> = score.sections.iter().map(|section| section.at).collect();
        self.starts("sections", &sections);
        for (i, marker) in score.markers.iter().enumerate() {
            self.require(
                marker.at <= self.length,
                || format!("markers[{i}].at"),
                "can't be after the end of the song",
            );
        }
    }

    /// Changes must be in order and come before the song ends.
    fn starts(&mut self, name: &str, starts: &[Tick]) {
        for (i, pair) in starts.windows(2).enumerate() {
            self.require(
                pair[1] > pair[0],
                || format!("{name}[{}].at", i + 1),
                "must be later than the one before",
            );
        }
        for (i, &at) in starts.iter().enumerate() {
            self.require(
                at < self.length,
                || format!("{name}[{i}].at"),
                "must come before the end of the song",
            );
        }
    }

    fn meter(&mut self, meter: &[Meter]) {
        let starts: Vec<_> = meter.iter().map(|meter| meter.at).collect();
        self.require(
            starts.first() == Some(&0),
            || "meter".to_owned(),
            "must have a first entry that starts at 0",
        );
        self.starts("meter", &starts);

        for (i, meter) in meter.iter().enumerate() {
            self.in_range(meter.beats, &METER_BEATS, || format!("meter[{i}].beats"));
            self.require(
                METER_UNITS.contains(&meter.unit),
                || format!("meter[{i}].unit"),
                "must be 1, 2, 4, 8, 16 or 32",
            );
        }
        for (i, pair) in meter.windows(2).enumerate() {
            let (before, after) = (&pair[0], &pair[1]);
            // Without a usable bar length there is no bar line to compare with.
            if !METER_BEATS.contains(&before.beats) || !METER_UNITS.contains(&before.unit) {
                continue;
            }
            if let Some(ticks) = after.at.checked_sub(before.at) {
                self.require(
                    ticks.is_multiple_of(before.ticks_per_bar()),
                    || format!("meter[{}].at", i + 1),
                    "must be the start of a bar",
                );
            }
        }
    }

    /// Every name and id has to be usable, and different from the others of its kind.
    fn names(&mut self, score: &Score) {
        let sections = score.sections.iter().map(|section| &section.name);
        let markers = score.markers.iter().map(|marker| &marker.name);
        for (list, names) in [
            ("sections", sections.collect::<Vec<_>>()),
            ("markers", markers.collect()),
        ] {
            let mut seen = HashSet::new();
            for (i, name) in names.into_iter().enumerate() {
                let path = || format!("{list}[{i}].name");
                self.require(!name.is_empty(), path, "must not be empty");
                self.require(seen.insert(name), path, "is already used");
            }
        }

        let mut seen = HashSet::new();
        for (i, recording) in score.recordings.iter().enumerate() {
            self.id(&recording.id, &mut seen, || {
                format!("recordings[{i}] ({}).id", recording.id)
            });
            self.require(
                !recording.file.is_empty(),
                || format!("recordings[{i}] ({}).file", recording.id),
                "must not be empty",
            );
        }

        // Tracks and buses share one set of ids, because both can be listened to.
        let mut seen = HashSet::new();
        for source in Source::all(score) {
            let (id, path) = (source.id(score), || format!("{}.id", source.path(score)));
            self.id(id, &mut seen, path);
            self.require(
                id != MASTER,
                path,
                "is the name of the last stop in the mixer",
            );
        }
    }

    fn routing(&mut self, score: &Score) {
        if let Err(sources) = mixing_order(score) {
            let first = sources[0];
            let ids: Vec<_> = sources.iter().map(|source| source.id(score)).collect();
            self.require(
                false,
                || format!("{}.channel", first.path(score)),
                &format!(
                    "sends sound around in a loop: {} to {}",
                    ids.join(" to "),
                    ids[0]
                ),
            );
        }
    }

    fn id<'b>(&mut self, id: &'b str, seen: &mut HashSet<&'b str>, path: impl Fn() -> String) {
        static PATTERN: LazyLock<Regex> = LazyLock::new(|| compile(ID));
        self.require(
            PATTERN.is_match(id),
            &path,
            "must be lowercase letters and digits, with single hyphens only between them",
        );
        self.require(seen.insert(id), path, "is already used");
    }

    fn tracks(&mut self, score: &Score) {
        for (i, track) in score.tracks.iter().enumerate() {
            let path = Source::Track(i).path(score);
            self.name(&track.instrument.name, &format!("{path}.instrument"));
            for (name, setting) in &track.instrument.settings {
                self.setting(setting, &format!("{path}.instrument.settings.{name}"));
            }
            for (i, note) in track.notes.iter().enumerate() {
                self.note(note, || format!("{path}.notes[{i}]"));
            }
            for (i, pair) in track.notes.windows(2).enumerate() {
                let (before, after) = (&pair[0], &pair[1]);
                self.require(
                    (before.at, before.pitch) < (after.at, after.pitch),
                    || format!("{path}.notes[{}]", i + 1),
                    "must start later than the note before, or start with it at a higher pitch",
                );
            }
        }
    }

    fn note(&mut self, note: &Note, path: impl Fn() -> String) {
        self.stretch(note.at, note.length, &path);
        self.in_range(note.pitch, &PITCH, || format!("{}.pitch", path()));
        self.in_range(note.velocity, &VELOCITY, || format!("{}.velocity", path()));
        self.knob(&note.bend, &BEND, note.length, || {
            format!("{}.bend", path())
        });
        self.knob(&note.gain_db, &GAIN_DB, note.length, || {
            format!("{}.gainDb", path())
        });
    }

    fn audio_tracks(&mut self, score: &Score) {
        for (i, track) in score.audio_tracks.iter().enumerate() {
            let path = Source::AudioTrack(i).path(score);
            for (i, clip) in track.clips.iter().enumerate() {
                self.clip(clip, || format!("{path}.clips[{i}]"));
            }
            for (i, pair) in track.clips.windows(2).enumerate() {
                self.require(
                    pair[0].at <= pair[1].at,
                    || format!("{path}.clips[{}].at", i + 1),
                    "can't be earlier than the clip before",
                );
            }
        }
    }

    fn clip(&mut self, clip: &Clip, path: impl Fn() -> String) {
        self.stretch(clip.at, clip.length, &path);
        if !self.recordings.contains(&&*clip.recording) {
            let path = format!("{}.recording", path());
            let known = &self.recordings;
            self.problems
                .push(Problem::unknown(path, &clip.recording, "recordings", known));
        }
        self.in_range(clip.skip_seconds, &(0.0..=MAX_SECONDS), || {
            format!("{}.skipSeconds", path())
        });
        self.knob(&clip.gain_db, &GAIN_DB, clip.length, || {
            format!("{}.gainDb", path())
        });
    }

    fn stretch(&mut self, at: Tick, length: Tick, path: &impl Fn() -> String) {
        self.require(
            length > 0,
            || format!("{}.length", path()),
            "must be at least 1",
        );
        self.require(
            u64::from(at) + u64::from(length) <= u64::from(self.length),
            path,
            "must finish by the end of the song",
        );
    }

    fn channel(&mut self, channel: &Channel, path: &str) {
        self.effects(&channel.effects, path);
        self.song_knob(&channel.gain_db, &GAIN_DB, &format!("{path}.gainDb"));
        self.song_knob(&channel.pan, &PAN, &format!("{path}.pan"));
        for (i, send) in channel.sends.iter().enumerate() {
            self.bus(&send.to, || format!("{path}.sends[{i}].to"));
            self.song_knob(
                &send.gain_db,
                &GAIN_DB,
                &format!("{path}.sends[{i}].gainDb"),
            );
        }
        if let Some(output) = &channel.output {
            self.bus(output, || format!("{path}.output"));
        }
    }

    fn bus(&mut self, id: &str, path: impl FnOnce() -> String) {
        if !self.buses.contains(&id) {
            self.problems
                .push(Problem::unknown(path(), id, "buses", &self.buses));
        }
    }

    fn effects(&mut self, effects: &[Effect], path: &str) {
        for (i, effect) in effects.iter().enumerate() {
            let path = format!("{path}.effects[{i}]");
            self.name(&effect.name, &path);
            for (name, setting) in &effect.settings {
                self.setting(setting, &format!("{path}.settings.{name}"));
            }
            if let Some(id) = &effect.sidechain
                && !self.sources.contains(&&**id)
            {
                let path = format!("{path}.sidechain");
                let known = &self.sources;
                self.problems
                    .push(Problem::unknown(path, id, "tracks and buses", known));
            }
        }
    }

    fn name(&mut self, name: &str, path: &str) {
        self.require(is_name(name), || format!("{path}.name"), NAME_RULE);
    }

    /// The instrument or effect decides which numbers it takes, so only the shape of the
    /// setting can be checked here.
    fn setting(&mut self, setting: &Setting, path: &str) {
        if let Setting::Number(knob) = setting {
            self.song_knob(knob, &(f64::MIN..=f64::MAX), path);
        }
    }

    /// A knob whose keys count from the start of the song.
    fn song_knob(&mut self, knob: &Knob, range: &RangeInclusive<f64>, path: &str) {
        self.knob(knob, range, self.length, || path.to_owned());
    }

    /// `length` is how long the thing that has the knob lasts.
    fn knob(
        &mut self,
        knob: &Knob,
        range: &RangeInclusive<f64>,
        length: Tick,
        path: impl Fn() -> String,
    ) {
        match knob {
            Knob::Fixed(value) => self.in_range(*value, range, path),
            Knob::Moving(curve) => self.curve(curve, range, length, path),
        }
    }

    fn curve(
        &mut self,
        curve: &Curve,
        range: &RangeInclusive<f64>,
        length: Tick,
        path: impl Fn() -> String,
    ) {
        self.require(
            !curve.keys.is_empty(),
            || format!("{}.keys", path()),
            "must have at least one key",
        );
        for (i, key) in curve.keys.iter().enumerate() {
            let path = || format!("{}.keys[{i}]", path());
            self.in_range(key.value, range, || format!("{}.value", path()));
            self.in_range(key.at, &(0..=length), || format!("{}.at", path()));
            if let Ease::Bezier(points) = key.ease {
                self.require(
                    points.iter().all(|point| (0.0..=1.0).contains(point)),
                    || format!("{}.ease", path()),
                    "must have four numbers from 0 to 1",
                );
            }
        }
        for (i, pair) in curve.keys.windows(2).enumerate() {
            self.require(
                pair[0].at <= pair[1].at,
                || format!("{}.keys[{}].at", path(), i + 1),
                "can't be earlier than the key before",
            );
        }
    }
}

/// What [`is_name`] asks for, in words that go on after the name.
pub const NAME_RULE: &str =
    "must look like owner/organ, made of letters and digits with single hyphens only between them";

/// Whether a score can use an instrument or an effect with this name. The form only matters if
/// there is an owner in front, because a library says which names there are without one.
#[must_use]
pub fn is_name(name: &str) -> bool {
    static PATTERN: LazyLock<Regex> = LazyLock::new(|| compile(NAME));
    PATTERN.is_match(name)
}

fn compile(pattern: &str) -> Regex {
    Regex::new(pattern).expect("the pattern is a constant and compiles")
}
