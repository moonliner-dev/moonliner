//! Whether one sound can be heard among others.
//!
//! The ear splits sound into its frequencies, though not sharply: each place in the inner ear
//! hears what is around one frequency, and overlaps with its neighbours. A sound is lost where
//! others excite the same places more.
//!
//! The width of these filters is that of [Glasberg and Moore
//! (1990)](https://doi.org/10.1016/0378-5955(90)90170-T), and their shape is the one that they
//! have at a moderate level, at which both sides are equally steep. Loud low sounds hide a little
//! more above them than this says.

use std::ops::Range;

use crate::{loudness::weight, spectrum::Spectrum};

/// Places in the inner ear that are looked at. There are two for the width of each filter.
pub const PLACES: usize = 77;

/// How much of a sound arrives at each place, as a power. The sum of two of them is what the ear
/// hears if both sounds play together.
pub type Excitation = [f64; PLACES];

/// Where a filter ends, in the unit of its steepness. It lets less than -60 dB through there.
const REACH: f64 = 17.0;

/// The width of a group of frequencies, compared to that of a filter.
const GROUP: f64 = 0.1;

/// The lowest frequency that anybody hears, in hertz.
const LOWEST: f64 = 20.0;

/// The largest difference in decibels that counts at one place. More than this makes a sound no
/// clearer, and no harder to hear.
const LARGEST: f64 = 30.0;

/// A model of the ear.
pub struct Ear {
    spectrum: Spectrum,
    /// Where each group of frequencies starts in the spectrum, and where the last one ends. They
    /// are so narrow that a filter lets all of a group through alike.
    groups: Vec<usize>,
    places: Vec<Place>,
}

struct Place {
    hertz: f64,
    /// How much the ear makes of a sound here.
    weight: f64,
    /// The first group that the filter lets through, and how much it lets through of each from
    /// there on.
    first: usize,
    filter: Vec<f64>,
}

impl Ear {
    /// Samples in the window that the ear hears at a time, which is 85 milliseconds.
    pub const WINDOW: usize = Self::SIZE as usize;

    /// Samples from one window to the next. They overlap by so much that it makes no difference
    /// where the first one starts.
    pub const STEP: usize = Self::WINDOW / 4;

    const SIZE: u16 = 4096;

    /// Prepares the filters.
    #[must_use]
    pub fn new() -> Self {
        let spectrum = Spectrum::new(Self::SIZE);
        let frequencies: Vec<f64> = spectrum.frequencies().collect();
        let first = frequencies.partition_point(|&hertz| hertz < LOWEST);
        let mut groups = vec![first];
        let mut middles = Vec::new();
        let mut start = first;
        while let Some(&lowest) = frequencies.get(start) {
            let in_group = |hertz: f64| hertz <= lowest + width(lowest) * GROUP;
            let end = frequencies.partition_point(|&hertz| in_group(hertz));
            middles.push(f64::midpoint(lowest, frequencies[end - 1]));
            groups.push(end);
            start = end;
        }
        let places = (0_u8..).take(PLACES).map(|place| {
            // Counted in widths of filters from the lowest sound, this is where the place is. The
            // paper has the equation the other way round.
            let hertz = (libm::exp10((1.0 + f64::from(place) / 2.0) / 21.4) - 1.0) / 0.004_37;
            Place::new(hertz, &middles)
        });
        Self {
            places: places.collect(),
            groups,
            spectrum,
        }
    }

    /// What arrives at each place of the ear from one window of sound.
    ///
    /// # Panics
    ///
    /// Panics if there aren't exactly [`WINDOW`](Self::WINDOW) frames.
    #[must_use]
    pub fn hear(&self, window: &[[f32; 2]]) -> Excitation {
        assert_eq!(window.len(), Self::WINDOW, "the window has another size");
        let powers = self.spectrum.powers(window);
        let groups = self.groups.iter().zip(&self.groups[1..]);
        let powers: Vec<f64> = groups
            .map(|(&start, &end)| powers[start..end].iter().sum())
            .collect();
        let mut excitation = [0.0; PLACES];
        for (sum, place) in excitation.iter_mut().zip(&self.places) {
            let through = powers[place.first..].iter().zip(&place.filter);
            *sum = through.map(|(power, gain)| power * gain).sum();
        }
        excitation
    }

    /// The part of a sound that is in a range of frequencies in hertz, as a power that is weighed
    /// like loudness.
    #[must_use]
    pub fn power(&self, sound: &Excitation, hertz: Range<f64>) -> f64 {
        let places = self.places.iter().zip(sound);
        let inside = places.filter(|(place, _)| hertz.contains(&place.hertz));
        // Neighbours overlap by half, so everything is counted twice.
        inside
            .map(|(place, power)| place.weight * power)
            .sum::<f64>()
            / 2.0
    }

    /// How far a sound stands out from others that play at the same time, in decibels from -30 to
    /// 30. At 0 it is as loud as the others together, in the places where it has its sound. The
    /// result is `None` if there is no sound.
    ///
    /// Below about -10, there is little left of it to notice. This leaves out that sounds from
    /// different sides are easier to tell apart.
    #[must_use]
    pub fn clearance(&self, sound: &Excitation, others: &Excitation) -> Option<f64> {
        let (mut sum, mut weights) = (0.0, 0.0);
        for ((place, &sound), &others) in self.places.iter().zip(sound).zip(others) {
            if sound > 0.0 {
                let difference = 10.0 * libm::log10(sound / others);
                // The root lies between the power, by which only the strongest tone of a sound
                // would count, and counting its faintest overtones just as much.
                let weight = (place.weight * sound).sqrt();
                sum += weight * difference.clamp(-LARGEST, LARGEST);
                weights += weight;
            }
        }
        (weights > 0.0).then(|| sum / weights)
    }
}

impl Default for Ear {
    fn default() -> Self {
        Self::new()
    }
}

impl Place {
    /// `groups` are the frequencies in the middle of each group.
    fn new(hertz: f64, groups: &[f64]) -> Self {
        let steepness = 4.0 / width(hertz);
        let distance = |other: f64| steepness * (other - hertz).abs();
        let is_out = |other: f64| other < hertz && distance(other) > REACH;
        let first = groups.partition_point(|&group| is_out(group));
        let reached = groups[first..].iter().map(|&group| distance(group));
        Self {
            hertz,
            weight: weight(hertz),
            first,
            filter: reached
                .take_while(|&distance| distance <= REACH)
                .map(|distance| (1.0 + distance) * libm::exp(-distance))
                .collect(),
        }
    }
}

/// The width of the filter around a frequency, both in hertz.
fn width(hertz: f64) -> f64 {
    24.7 * (0.004_37 * hertz + 1.0)
}
