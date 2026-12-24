//! Checking the values in a score.
//!
//! The checks list every wrong value, not only the first. Agents fix what they are
//! told about, so they need the whole list at once.

use std::{collections::HashSet, fmt, ops::RangeInclusive, sync::LazyLock};

use regex_lite::Regex;

use crate::{
    VERSION,
    model::{
        BPM, GAIN_DB, INSTRUMENT, MAX_SECONDS, METER_BEATS, METER_UNITS, Meter, Note, PAN, PITCH,
        Score, TRACK_ID, Tick, Track, VELOCITY,
    },
    timeline::duration,
};

/// One thing that is wrong with a score.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Problem {
    /// Where the problem is, such as `tracks[0].notes[3].pitch`.
    pub path: String,
    /// What is wrong, and what is allowed instead.
    pub message: String,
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
        let mut checker = Checker::default();
        checker.score(self);
        checker.problems
    }
}

#[derive(Default)]
struct Checker {
    problems: Vec<Problem>,
}

impl Checker {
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

    fn in_range<T>(&mut self, value: T, range: &RangeInclusive<T>, path: impl FnOnce() -> String)
    where
        T: Copy + PartialOrd + fmt::Display,
    {
        if !range.contains(&value) {
            let (start, end) = (range.start(), range.end());
            let message = format!("is {value}, but must be from {start} to {end}");
            self.require(false, path, &message);
        }
    }

    /// Changes must be in order and come before the song ends.
    fn starts(&mut self, name: &str, starts: &[Tick], length: Tick) {
        for (i, pair) in starts.windows(2).enumerate() {
            self.require(
                pair[1] > pair[0],
                || format!("{name}[{}].at", i + 1),
                "must be later than the one before",
            );
        }
        for (i, &at) in starts.iter().enumerate() {
            self.require(
                at < length,
                || format!("{name}[{i}].at"),
                "must come before the end of the song",
            );
        }
    }

    fn starts_at_zero(&mut self, name: &str, starts: &[Tick]) {
        self.require(
            starts.first() == Some(&0),
            || name.to_owned(),
            "must have a first entry that starts at 0",
        );
    }

    fn score(&mut self, score: &Score) {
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
        // With no length, everything would seem to come after the end.
        let length = if score.length > 0 {
            score.length
        } else {
            Tick::MAX
        };

        let tempo: Vec<_> = score.tempo.iter().map(|tempo| tempo.at).collect();
        self.starts_at_zero("tempo", &tempo);
        self.starts("tempo", &tempo, length);
        for (i, tempo) in score.tempo.iter().enumerate() {
            self.in_range(tempo.bpm, &BPM, || format!("tempo[{i}].bpm"));
        }
        // The duration means nothing if the length or a tempo is wrong.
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

        self.meter(&score.meter, length);

        let sections: Vec<_> = score.sections.iter().map(|section| section.at).collect();
        self.starts("sections", &sections, length);
        let mut names = HashSet::new();
        for (i, section) in score.sections.iter().enumerate() {
            let path = || format!("sections[{i}].name");
            self.require(!section.name.is_empty(), path, "must not be empty");
            self.require(names.insert(&section.name), path, "is already used");
        }

        let mut ids = HashSet::new();
        for (i, track) in score.tracks.iter().enumerate() {
            let path = format!("tracks[{i}]");
            self.require(
                ids.insert(&track.id),
                || format!("{path}.id"),
                "is already used",
            );
            self.track(track, length, &path);
        }
    }

    fn meter(&mut self, meter: &[Meter], length: Tick) {
        let starts: Vec<_> = meter.iter().map(|meter| meter.at).collect();
        self.starts_at_zero("meter", &starts);
        self.starts("meter", &starts, length);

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

    fn track(&mut self, track: &Track, length: Tick, path: &str) {
        static ID: LazyLock<Regex> = LazyLock::new(|| compile(TRACK_ID));
        static NAME: LazyLock<Regex> = LazyLock::new(|| compile(INSTRUMENT));

        self.require(
            ID.is_match(&track.id),
            || format!("{path}.id"),
            "must be lowercase letters and digits, with single hyphens only between them",
        );
        self.require(
            NAME.is_match(&track.instrument),
            || format!("{path}.instrument"),
            "must look like family/name@version, such as bass/round-low@1",
        );
        self.in_range(track.gain_db, &GAIN_DB, || format!("{path}.gainDb"));
        self.in_range(track.pan, &PAN, || format!("{path}.pan"));

        for (i, note) in track.notes.iter().enumerate() {
            self.note(note, length, || format!("{path}.notes[{i}]"));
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

    fn note(&mut self, note: &Note, length: Tick, path: impl Fn() -> String) {
        self.require(
            note.length > 0,
            || format!("{}.length", path()),
            "must be at least 1",
        );
        self.require(
            u64::from(note.at) + u64::from(note.length) <= u64::from(length),
            &path,
            "must finish by the end of the song",
        );
        self.in_range(note.pitch, &PITCH, || format!("{}.pitch", path()));
        self.in_range(note.velocity, &VELOCITY, || format!("{}.velocity", path()));
    }
}

fn compile(pattern: &str) -> Regex {
    Regex::new(pattern).expect("the pattern is a constant and compiles")
}
