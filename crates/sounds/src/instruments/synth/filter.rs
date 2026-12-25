//! Filters, which give a sound its colour and its movement.
//!
//! A filter that is driven works at four times the sample rate, which has room for most of the
//! overtones that this adds. At 24 dB, all tones that don't belong to a saw or a square of up to
//! 3.5 kHz are at least 60 dB quieter than its loudest harmonic after a low-pass at 3 kHz. After a
//! high-pass they are at least 47 dB quieter, because it takes away most of the note as well.

use std::array::from_fn;

use moonliner_engine::{BLOCK, Frame, SAMPLE_RATE, Settings};

use super::{
    dial::RoutedDial,
    formants::{Formant, formants},
    routing::{Source, Sources},
};
use crate::{
    controls::{Dial, HIGHEST, LOWEST, named},
    dsp::{Drive, FIRST_Q, FLAT_Q, FilterShape, Line, Memo, StateVariable, or_silence, pressed},
};

/// The most semitones that a source can move the cutoff by, which is from one end of what can
/// be heard to the other.
const FURTHEST: f64 = 120.0;

/// The cutoff at which the vowels are those of a man. Above it, the mouth is smaller.
const MOUTH: f64 = 1000.0;

/// How much louder the formants are made, because little of the sound is left between them.
const LOUDNESS: f64 = 3.0;

/// Takes some frequencies away, and makes those around the cutoff louder.
#[derive(Clone)]
pub(super) struct Filter {
    kind: FilterType,
    cutoff: RoutedDial,
    resonance: RoutedDial,
    drive_db: Dial,
    /// Only the first filter can speak.
    vowel: Option<RoutedDial>,
    drive: Drive,
    formants: Memo<f64, [Formant; 3]>,
    filters: [StateVariable; 3],
    /// There is none until it is needed.
    comb: Option<Comb>,
}

#[derive(Clone, Copy, PartialEq)]
enum FilterType {
    Off,
    /// Lets one side of the cutoff through, either steeply or not, or what is around it.
    Pass(FilterShape, bool),
    Comb,
    Vowel,
}

impl Filter {
    /// A filter that has every type but the vowels.
    pub(super) fn new(settings: &mut Settings<'_>, part: &str) -> Self {
        let kind = Self::kind(settings, part, "", &[]);
        Self::with(settings, part, kind, None)
    }

    /// A filter that can also speak.
    pub(super) fn with_vowels(settings: &mut Settings<'_>, part: &str) -> Self {
        let about = " `vowel` is a mouth, which is deeper below 1000 Hz and higher \
                     above it. It gets quieter as the resonance rises.";
        let kind = Self::kind(settings, part, about, &[("vowel", FilterType::Vowel)]);
        let vowel = RoutedDial::plain(
            settings,
            &Source::VELOCITY_AND_FREE,
            &named(part, "Vowel"),
            &format!(
                "The vowel: a, e, i, o and u, every 0.25. Only used if `{part}Type` is `vowel`."
            ),
            0.0,
            0.0..=1.0,
        );
        Self::with(settings, part, kind, Some(vowel))
    }

    fn kind(
        settings: &mut Settings<'_>,
        part: &str,
        about_more: &str,
        more: &[(&str, FilterType)],
    ) -> FilterType {
        let kinds = [
            ("off", FilterType::Off),
            ("lowPass12", FilterType::Pass(FilterShape::LowPass, false)),
            ("lowPass24", FilterType::Pass(FilterShape::LowPass, true)),
            ("highPass12", FilterType::Pass(FilterShape::HighPass, false)),
            ("highPass24", FilterType::Pass(FilterShape::HighPass, true)),
            ("bandPass", FilterType::Pass(FilterShape::BandPass, false)),
            ("notch", FilterType::Pass(FilterShape::Notch, false)),
            ("comb", FilterType::Comb),
        ];
        settings.choice(
            &named(part, "Type"),
            &format!(
                "What the filter takes away. The low passes take what is above the cutoff, and \
                 the high passes what is below it. They fall by 12 or 24 dB per octave. \
                 `bandPass` takes what is far from the cutoff, and `notch` what is close to it. \
                 `comb` lets the cutoff and all its overtones ring, like a string. It gets no \
                 higher than 16 kHz, and the higher it is, the shorter it rings.{about_more}"
            ),
            &[&kinds, more].concat(),
        )
    }

    fn with(
        settings: &mut Settings<'_>,
        part: &str,
        kind: FilterType,
        vowel: Option<RoutedDial>,
    ) -> Self {
        let semitones = named(part, "Semitones");
        let cutoff = Dial::ratio(
            settings,
            &named(part, "CutoffHz"),
            &format!(
                "Where the filter starts to work. `{}` at 12 lets it follow the note. Does \
                 nothing while `{part}Type` is `off`.",
                named("keyTo", &semitones)
            ),
            1000.0,
            LOWEST..=HIGHEST,
        );
        Self {
            kind,
            cutoff: RoutedDial::new(settings, cutoff, &Source::ALL, &semitones, FURTHEST),
            resonance: {
                let name = named(part, "Resonance");
                let about = format!(
                    "How much the cutoff itself stands out, where 1 is as loud as it came in. \
                     0.707 is neutral, and from about 4 up the cutoff whistles. A band-pass and a \
                     notch get narrower instead, and a comb rings for longer. Does nothing while \
                     `{part}Type` is `off`."
                );
                // Others move it by an amount, and not by a ratio.
                let dial = Dial::ratio(settings, &name, &about, FLAT_Q, 0.5..=20.0).evenly();
                RoutedDial::new(settings, dial, &Source::VELOCITY_AND_FREE, &name, 20.0)
            },
            drive_db: Dial::new(
                settings,
                &named(part, "DriveDb"),
                &format!(
                    "How hard the filter is driven. This adds overtones and makes quiet sounds \
                     louder. It also presses the resonance down, so a filter that is driven hard \
                     whistles less. Does nothing while `{part}Type` is `off`."
                ),
                0.0,
                0.0..=24.0,
            ),
            vowel,
            drive: Drive::new(),
            formants: Memo::new(),
            filters: from_fn(|_| StateVariable::new()),
            comb: None,
        }
    }

    /// Whether it can add overtones, which need room above those that can be heard.
    pub(super) fn is_driven(&self) -> bool {
        self.kind != FilterType::Off && self.drive_db.range() != (0.0..=0.0)
    }

    /// Filters the sound of a block, in which there are `times` samples for each one that is
    /// heard.
    pub(super) fn process(&mut self, audio: &mut [Frame], sources: &mut Sources<'_>, times: u8) {
        if self.kind == FilterType::Off {
            return;
        }
        let (cutoffs, resonances) = (self.cutoff.values(sources), self.resonance.values(sources));
        let drives = self.drive_db.values(sources.phrase.start);
        let vowels = self.vowel.as_mut().map(|vowel| vowel.values(sources));
        let vowels = vowels.unwrap_or([0.0; BLOCK]);
        let is_driven = self.is_driven();
        // To the filter, more samples in a second are the same as a lower cutoff.
        let lower = 1.0 / f64::from(times);
        for (i, frames) in audio.chunks_exact_mut(times.into()).enumerate() {
            let hertz = cutoffs[i] * lower;
            let drive = self.drive.strength(drives[i]);
            for frame in frames {
                if is_driven {
                    *frame = self.drive.press(*frame, drive);
                }
                *frame = match self.kind {
                    FilterType::Off => *frame,
                    FilterType::Pass(shape, is_steep) => {
                        self.pass(*frame, shape, is_steep, hertz, resonances[i], drive)
                    }
                    FilterType::Comb => {
                        let new = || Comb::new(hertz, LOWEST * lower);
                        let comb = self.comb.get_or_insert_with(new);
                        comb.process(*frame, hertz, resonances[i], drive)
                    }
                    FilterType::Vowel => self.speak(*frame, vowels[i], hertz, resonances[i]),
                };
            }
        }
    }

    fn pass(
        &mut self,
        mut frame: Frame,
        shape: FilterShape,
        is_steep: bool,
        hertz: f64,
        mut q: f64,
        drive: f64,
    ) -> Frame {
        let [first, second, _] = &mut self.filters;
        if is_steep {
            frame = first.process(frame, shape, hertz, FIRST_Q);
            q /= FIRST_Q;
        }
        second.process_driven(frame, shape, hertz, q, drive)
    }

    /// Lets each formant of a vowel through, as the mouth does.
    fn speak(&mut self, frame: Frame, vowel: f64, hertz: f64, q: f64) -> Frame {
        let formants = self.formants.get(vowel, formants);
        let mut sum = [0.0; 2];
        for (filter, formant) in self.filters.iter_mut().zip(formants) {
            let hertz = (formant.hertz / MOUTH * hertz).min(HIGHEST);
            let q = formant.q * q / FLAT_Q;
            let part = filter.process(frame, FilterShape::BandPass, hertz, q);
            // Every other formant is upside down, as in Klatt's paper. The sound between two of
            // them would otherwise cancel out.
            for (sum, sample) in sum.iter_mut().zip(part) {
                *sum = LOUDNESS * formant.level * sample - *sum;
            }
        }
        sum
    }
}

/// Sends a sound round and round, so that it rings at the pitch at which it comes back.
///
/// See J. O. Smith, [*Physical Audio Signal
/// Processing*](https://ccrma.stanford.edu/~jos/pasp/Feedback_Comb_Filters.html).
#[derive(Clone)]
struct Comb {
    line: Line<2>,
    /// How many samples ago the sound was that comes back.
    ago: f64,
}

impl Comb {
    /// A comb that starts to ring at `hertz`, and can get as low as `lowest`.
    fn new(hertz: f64, lowest: f64) -> Self {
        Self {
            line: Line::new(f64::from(SAMPLE_RATE) / lowest),
            ago: f64::from(SAMPLE_RATE) / hertz,
        }
    }

    fn process(&mut self, frame: Frame, hertz: f64, resonance: f64, drive: f64) -> Frame {
        // It moves no faster than time does. The sound is then never played backwards or more
        // than twice as fast, and a cutoff that jumps doesn't click.
        let way = f64::from(SAMPLE_RATE) / hertz - self.ago;
        self.ago += way.clamp(-1.0, 1.0);
        // What comes back is pressed at most as much as what is at full level can be without
        // getting much quieter. It never gets louder, which would let the comb ring forever.
        let strength = pressed(drive, 1.0);
        let back = self.line.read(self.ago);
        // The loudest that it gets is 1 / (1 - feedback) = 1 + resonance.
        let feedback = resonance / (1.0 + resonance);
        let sum =
            [0, 1].map(|side| or_silence(frame[side] + pressed(back[side], strength) * feedback));
        self.line.write(sum);
        sum
    }
}
