//! When things happen in a song.

use moonliner_score::{TICKS_PER_QUARTER, Tick, Timeline, ValidScore};
use schemars::JsonSchema;
use serde::Serialize;

/// When everything in a song happens, in seconds from its start, so that a video can cut there.
#[derive(Clone, Debug, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Times {
    /// Where the song ends. Its last sounds can ring on.
    pub seconds: f64,
    /// Where each bar starts.
    pub bars: Vec<f64>,
    /// Where each beat is, as the time signatures count them.
    pub beats: Vec<f64>,
    /// The named parts of the song.
    pub sections: Vec<SectionTimes>,
    /// The markers of the score.
    pub markers: Vec<MarkerTime>,
}

/// When a named part of a song starts and ends.
#[derive(Clone, Debug, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SectionTimes {
    /// Its name in the score.
    pub name: String,
    /// Where it starts.
    pub start_seconds: f64,
    /// Where the next one starts, or the song ends.
    pub end_seconds: f64,
}

/// When a marker is.
#[derive(Clone, Debug, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MarkerTime {
    /// Its name in the score.
    pub name: String,
    /// Where it is.
    pub seconds: f64,
}

impl Times {
    /// Works out the times of a score.
    #[must_use]
    pub fn new(score: &ValidScore) -> Self {
        let timeline = Timeline::new(score);
        let seconds = |tick: Tick| timeline.seconds(tick);
        let (mut bars, mut beats) = (Vec::new(), Vec::new());
        let mut at = 0;
        while at < score.length {
            beats.push(seconds(at));
            if timeline.position(at).beat == 1 {
                bars.push(seconds(at));
            }
            let meters = score.meter.iter().take_while(|meter| meter.at <= at);
            at += TICKS_PER_QUARTER * 4 / meters.last().map_or(4, |meter| meter.unit);
        }
        let ends = score.sections.iter().skip(1).map(|section| section.at);
        let sections = score.sections.iter().zip(ends.chain([score.length]));
        let markers = score.markers.iter();
        Self {
            seconds: seconds(score.length),
            bars,
            beats,
            sections: sections
                .map(|(section, end)| SectionTimes {
                    name: section.name.clone(),
                    start_seconds: seconds(section.at),
                    end_seconds: seconds(end),
                })
                .collect(),
            markers: markers
                .map(|marker| MarkerTime {
                    name: marker.name.clone(),
                    seconds: seconds(marker.at),
                })
                .collect(),
        }
    }
}
