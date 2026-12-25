//! A report as text, in tables with a column for each section or bar.

use std::{
    fmt::{self, Display, Formatter, Write},
    ops::Range,
};

use moonliner_meters::BANDS;

use crate::report::{Bar, Kind, MUCH_IN_MONO, Place, Report};

/// The width of the first column, unless a track has a longer name.
const NAME: usize = 24;

/// How loud the mids of nine in ten songs are without their drums. This isn't from a paper, but
/// from 66 songs of different kinds that were written to test this report.
const USUAL_MIDS: Range<f64> = -10.0..0.0;

const LEGEND: &str = "\
. is nothing to hear, and silent a track that plays but makes no sound.
clearance: how far a track is above everything else in the places where it has its sound.
buried: for how much of its time that is less than -10 dB, where loud moments count more.
ducked: how far effects that listen to another sound push it down at a typical hit. 1 or 2 dB
  make room, and from about 4 on it pumps, which is a style in dance music and a mistake elsewhere.
sways: how far its balance swings to the left and to the right. From about 5 on it wanders, but
  a piano does so by itself, because its low and high notes come from different sides.
";

/// The width of a column for a section, unless its name is longer.
const SECTION: usize = 8;

/// The letters of a longer name that are left out.
const LONGEST_SECTION: usize = 14;

/// The width of a column for a bar.
const BAR: usize = 5;

/// The columns of bars in a table, and in all of them together. In a longer song, 2, 4 or more
/// bars share a column.
const BARS_IN_TABLE: usize = 16;
const BAR_COLUMNS: usize = 32;

/// What hides a track is only written if it is buried for more than this share of its time, in
/// percent.
const OFTEN: f64 = 25.0;

const NOTES: [&str; 12] = [
    "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
];

impl Display for Report {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let (title, bars, seconds) = (&self.title, self.bars.len(), self.song.seconds);
        writeln!(f, "{title}: {bars} bars, {seconds:.1} s")?;
        self.write_remarks(f)?;
        self.write_song(f)?;
        self.write_sections(f)?;
        self.write_tracks(f)?;
        self.write_bars(f)
    }
}

/// Where something is, such as `bars 9-12 (20.0-30.0 s)`.
impl Display for Place {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let [start, end] = self.seconds;
        let word = if self.bars[0] == self.bars[1] {
            "bar"
        } else {
            "bars"
        };
        write!(f, "{word} {} ({start:.1}", numbers(self.bars))?;
        if end > start {
            write!(f, "-{end:.1}")?;
        }
        write!(f, " s)")
    }
}

impl Report {
    fn write_remarks(&self, f: &mut Formatter<'_>) -> fmt::Result {
        if self.remarks.is_empty() {
            return writeln!(f, "\nNone of the usual mistakes was found.");
        }
        writeln!(f, "\nPROBABLY WRONG")?;
        for (number, remark) in (1..).zip(&self.remarks) {
            writeln!(f, "{number}. {remark}")?;
        }
        Ok(())
    }

    fn write_song(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let song = &self.song;
        writeln!(f)?;
        let mut line = |name: &str, value: Option<f64>, unit: &str, about: &str| {
            let value = value.map_or("none".to_owned(), |value| format!("{value:.1}"));
            let line = format!("{name:NAME$}{value:>8} {unit:4}  {about}");
            writeln!(f, "{}", line.trim_end())
        };
        line("loudness", song.loudness, "LUFS", "-14 is usual for videos")?;
        if let Some(loudest) = song.loudest {
            let about = format!("above that, in {}", loudest.at);
            line("loudest 3 seconds", Some(loudest.above), "dB", &about)?;
        }
        line("true peak", song.true_peak, "dB", "0 is full level")?;
        let much = format!("{MUCH_IN_MONO} is a lot");
        line("lost in mono", song.mono_loss, "dB", &much)?;
        let over: Vec<_> = song.over_full_level.iter().map(Place::to_string).collect();
        let about = if over.is_empty() {
            "never over full level".to_owned()
        } else {
            format!("over full level in {}", over.join(", "))
        };
        line(
            "peak before the master",
            song.peak_before_master,
            "dB",
            &about,
        )?;
        if let Some(pressed) = song.pressed {
            let about = format!("at most, in {}", pressed.at);
            line("pressed by the master", Some(pressed.by), "dB", &about)?;
        }
        line("silent from", song.silent_from_seconds, "s", "")
    }

    fn write_sections(&self, f: &mut Formatter<'_>) -> fmt::Result {
        writeln!(f)?;
        self.row(f, "SECTION", |i| shortened(&self.sections[i].name), "")?;
        self.row(f, "bars", |i| numbers(self.sections[i].at.bars), "")?;
        let start = |i: usize| format!("{:.1}", self.sections[i].at.seconds[0]);
        self.row(f, "from second", start, "")?;
        let loudness = |i: usize| level(self.sections[i].loudness);
        self.row(f, "loudness, LUFS", loudness, "")?;

        writeln!(f)?;
        self.row(f, "TONE, dB of the mix", |_| String::new(), "   usual")?;
        for (band, range) in BANDS.iter().enumerate() {
            let hertz = &range.hertz;
            let name = format!("{}, {}-{} Hz", range.name, hertz.start, hertz.end);
            let share = |i: usize| {
                level(
                    self.sections[i]
                        .tone
                        .get(band)
                        .and_then(|share| share.level),
                )
            };
            let usual = format!("   {} to {}", range.usual.start, range.usual.end);
            self.row(f, &name, share, &usual)?;
        }
        let mids = |i: usize| level(self.sections[i].music_mids);
        let usual = format!("   {} to {}", USUAL_MIDS.start, USUAL_MIDS.end);
        self.row(f, "300-3000 Hz, no drums", mids, &usual)
    }

    fn write_tracks(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let titles = "   clearance  buried  ducked   sways  mostly under";
        writeln!(f)?;
        self.row(f, "TRACKS, dB of the mix", |_| String::new(), titles)?;
        for track in &self.tracks {
            let cell = |i: usize| match &track.sections[i] {
                part if part.level.is_some() => level(part.level),
                part if part.plays => "silent".to_owned(),
                _ => ".".to_owned(),
            };
            let decibels = |value: Option<f64>| match value {
                Some(value) => format!("{value:.0} dB"),
                None => ".".to_owned(),
            };
            let (clearance, buried, under) = match &track.clearance {
                Some(clearance) => {
                    let hider = clearance.hidden_by.clone();
                    let under = hider.filter(|_| clearance.buried > OFTEN);
                    let level = format!("{} dB", level(Some(clearance.level)));
                    (
                        level,
                        format!("{:.0} %", clearance.buried),
                        under.unwrap_or_default(),
                    )
                }
                None if track.kind == Kind::Bus => ("bus".to_owned(), String::new(), String::new()),
                None => Default::default(),
            };
            let (ducked, sways) = (decibels(track.ducked), decibels(track.sways));
            let end = format!("   {clearance:>9}  {buried:>6}  {ducked:>6}  {sways:>6}  {under}");
            self.row(f, &track.id, cell, &end)?;
        }
        f.write_str(LEGEND)
    }

    /// Writes a line with a column for each section.
    fn row(
        &self,
        f: &mut Formatter<'_>,
        name: &str,
        cell: impl Fn(usize) -> String,
        end: &str,
    ) -> fmt::Result {
        let longest = self.tracks.iter().map(|track| track.id.len() + 2).max();
        let width = longest.unwrap_or(0).max(NAME);
        let mut line = format!("{name:width$}");
        for (i, section) in self.sections.iter().enumerate() {
            let width = shortened(&section.name).chars().count() + 2;
            let cell = cell(i);
            write!(line, "{cell:>0$}", width.max(SECTION))?;
        }
        writeln!(f, "{}", (line + end).trim_end())
    }

    fn write_bars(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let mut together = 1;
        while self.bars.len() > BAR_COLUMNS * together {
            together *= 2;
        }
        let columns: Vec<&[Bar]> = self.bars.chunks(together).collect();
        for table in columns.chunks(BARS_IN_TABLE) {
            writeln!(f)?;
            let mut row = |name: &str, cell: &dyn Fn(&[Bar]) -> String| {
                write!(f, "{name:NAME$}")?;
                for bars in table {
                    // A line shows where each section starts.
                    let starts = |bar: &Bar| {
                        let mut sections = self.sections.iter();
                        sections.any(|section| section.at.bars[0] == bar.at.bars[0])
                    };
                    let edge = if bars.iter().any(starts) { '|' } else { ' ' };
                    write!(f, "{edge}{:>BAR$}", cell(bars))?;
                }
                writeln!(f)
            };
            row("BAR", &|bars| bars[0].at.bars[0].to_string())?;
            row("loudness, LUFS", &|bars| {
                level(highest(bars, |bar| bar.loudness))
            })?;
            row("sub and bass, LUFS", &|bars| {
                level(highest(bars, |bar| bar.low_end))
            })?;
            row("notes", &|bars| {
                let notes: usize = bars.iter().map(|bar| bar.notes).sum();
                (notes / bars.len()).to_string()
            })?;
            row("highest note", &|bars| {
                highest(bars, |bar| bar.highest_pitch).map_or(".".to_owned(), note)
            })?;
            row("tracks heard", &|bars| {
                let tracks = bars.iter().map(|bar| bar.tracks).max();
                tracks.unwrap_or(0).to_string()
            })?;
        }
        Ok(())
    }
}

fn highest(bars: &[Bar], value: impl Fn(&Bar) -> Option<f64>) -> Option<f64> {
    bars.iter().filter_map(value).max_by(f64::total_cmp)
}

fn level(level: Option<f64>) -> String {
    // Adding 0 turns -0 into 0.
    level.map_or(".".to_owned(), |level| {
        format!("{:.0}", level.round() + 0.0)
    })
}

/// The first and the last of some bars, or the only one.
fn numbers([first, last]: [u32; 2]) -> String {
    if first == last {
        first.to_string()
    } else {
        format!("{first}-{last}")
    }
}

/// The name of a MIDI note, where 60 is C4.
fn note(pitch: f64) -> String {
    #[expect(clippy::cast_possible_truncation, reason = "a pitch is at most 127")]
    let key = pitch.round() as i32;
    let name = usize::try_from(key.rem_euclid(12)).map_or("", |i| NOTES[i]);
    format!("{name}{}", key.div_euclid(12) - 1)
}

fn shortened(name: &str) -> String {
    name.chars().take(LONGEST_SECTION).collect()
}
