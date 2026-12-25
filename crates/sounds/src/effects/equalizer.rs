//! An equaliser.

use moonliner_engine::{Block, Effect, Settings, Time, samples};

use crate::{
    controls::{Dial, GLIDE, HIGHEST, LOWEST, SHARPEN},
    dsp::{FLAT_Q, FilterShape, LONGEST_FILTER_TAIL, StateVariable, gain},
};

/// Makes parts of the sound louder or quieter.
///
/// The bands have the names that they have on a mixing desk, and not numbers. A name tells
/// where the band usually is, and that only the outer two go on to the end of the range.
pub(crate) struct Equalizer {
    /// Those that are turned up or down at some time in the song.
    bands: Vec<Band>,
}

struct Band {
    shape: fn(f64) -> FilterShape,
    frequency: Dial,
    gain_db: Dial,
    q: Dial,
    filter: StateVariable,
}

impl Equalizer {
    pub(crate) fn new(settings: &mut Settings<'_>) -> Self {
        let bands = [
            Band::shelf(
                settings,
                ("lowShelf", 100.0, "below"),
                FilterShape::LowShelf,
                "Turns the bass up or down, for a fuller or a thinner sound.",
            ),
            Band::bell(
                settings,
                ("lowMid", 300.0),
                "Turns the warmth up or down. Too much of it sounds muddy.",
            ),
            Band::bell(
                settings,
                ("mid", 1000.0),
                "Turns the body of voices and instruments up or down. Too much of it sounds like \
                 a telephone.",
            ),
            Band::bell(
                settings,
                ("highMid", 3000.0),
                "Turns the bite and the clarity up or down. Too much of it sounds harsh.",
            ),
            Band::shelf(
                settings,
                ("highShelf", 10_000.0, "above"),
                FilterShape::HighShelf,
                "Turns the air up or down, for a brighter or a duller sound.",
            ),
        ];
        let is_used = |band: &Band| band.gain_db.range() != (0.0..=0.0);
        Self {
            bands: bands.into_iter().filter(is_used).collect(),
        }
    }
}

impl Band {
    fn shelf(
        settings: &mut Settings<'_>,
        (name, hertz, side): (&str, f64, &str),
        shape: fn(f64) -> FilterShape,
        about_gain: &str,
    ) -> Self {
        let about = format!("Where the shelf starts. Everything {side} it is turned up or down.");
        let q = "How suddenly the shelf starts. Above 0.707, the sound right next to it is \
                 turned the other way.";
        let hertz = (about.as_str(), hertz);
        Self::new(settings, name, shape, hertz, about_gain, (q, FLAT_Q))
    }

    fn bell(settings: &mut Settings<'_>, (name, hertz): (&str, f64), about_gain: &str) -> Self {
        let hertz = ("The middle of the band.", hertz);
        let q = "How narrow the band is. 1 is about an octave and a half, and 20 is little more \
                 than a single tone.";
        Self::new(
            settings,
            name,
            FilterShape::Bell,
            hertz,
            about_gain,
            (q, 1.0),
        )
    }

    fn new(
        settings: &mut Settings<'_>,
        name: &str,
        shape: fn(f64) -> FilterShape,
        (about_hertz, hertz): (&str, f64),
        about_gain: &str,
        (about_q, q): (&str, f64),
    ) -> Self {
        let hertz_name = format!("{name}Hz");
        let gain_name = format!("{name}GainDb");
        let q_name = format!("{name}Q");
        Self {
            shape,
            frequency: Dial::ratio(settings, &hertz_name, about_hertz, hertz, LOWEST..=HIGHEST),
            gain_db: Dial::new(settings, &gain_name, about_gain, 0.0, -24.0..=24.0).slowly(GLIDE),
            q: Dial::ratio(settings, &q_name, about_q, q, 0.1..=20.0).slowly(SHARPEN),
            filter: StateVariable::new(),
        }
    }

    fn tail_seconds(&self) -> f64 {
        let (lowest, highest) = self.gain_db.range().into_inner();
        // A gain makes a bell sharper or blunter, and moves a shelf, by its square root at most.
        let stretch = gain(lowest.abs().max(highest.abs()) / 2.0);
        StateVariable::tail_seconds(&self.frequency.range(), &self.q.range(), stretch)
    }
}

impl Effect for Equalizer {
    fn process(&mut self, start: Time, audio: &mut Block, _: Option<&Block>) {
        for band in &mut self.bands {
            let frequency = band.frequency.values(start);
            let (gain_db, q) = (band.gain_db.values(start), band.q.values(start));
            for (((frame, hertz), db), q) in audio.iter_mut().zip(frequency).zip(gain_db).zip(q) {
                *frame = band.filter.process(*frame, (band.shape)(db), hertz, q);
            }
        }
    }

    fn tail(&self) -> Time {
        let tails = self.bands.iter().map(Band::tail_seconds);
        samples(tails.sum::<f64>().min(LONGEST_FILTER_TAIL))
    }
}
