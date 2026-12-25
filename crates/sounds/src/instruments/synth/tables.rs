//! The waves that the synth comes with.
//!
//! Every one of them is worked out from a formula, and none is a recording.

use std::{f64::consts::PI, sync::OnceLock};

use super::{
    formants::formants,
    wavetable::{HARMONICS, Harmonic, Wavetable},
};

/// The harmonics that the drawbars of an organ stand for, without the two below the note.
const DRAWBARS: [u32; 7] = [1, 2, 3, 4, 5, 6, 8];

/// The pitch in hertz at which the vowels are true. The higher the note, the smaller the
/// mouth.
const VOICE: f64 = 110.0;

/// Where the classic waves are in the table of shapes.
pub(super) const SINE: f64 = 0.0;
pub(super) const TRIANGLE: f64 = 1.0 / 3.0;
pub(super) const SAW: f64 = 2.0 / 3.0;
pub(super) const SQUARE: f64 = 1.0;

/// Waves in a row, by name.
#[derive(Clone, Copy)]
pub(super) enum Table {
    /// A sine, a triangle, a saw and a square.
    Shapes,
    /// From a square to a thin pulse.
    Pulse,
    /// From one vowel to the next.
    Vowels,
    /// A sine that is bent more and more by one that is five times as high.
    Bells,
    /// One drawbar of an organ after the other.
    Organ,
    /// A sine in fewer and fewer steps.
    Digital,
}

impl Table {
    /// The waves of this name. They are drawn when they are first needed, and then shared by
    /// all notes of all songs.
    pub(super) fn waves(self) -> &'static Wavetable {
        static DRAWN: [OnceLock<Wavetable>; 6] = [const { OnceLock::new() }; 6];
        DRAWN[self as usize].get_or_init(|| {
            let frames = self.frames();
            let spectrum = |frame| (1..=HARMONICS).map(|k| self.harmonic(frame, k)).collect();
            Wavetable::new(&(0..frames).map(spectrum).collect::<Vec<_>>())
        })
    }

    fn frames(self) -> u32 {
        match self {
            Self::Shapes => 4,
            Self::Organ => 7,
            Self::Digital => 22,
            Self::Pulse | Self::Bells => 32,
            Self::Vowels => 33,
        }
    }

    /// How much there is of the harmonic `k` in a frame. The note itself is 1.
    fn harmonic(self, frame: u32, k: u32) -> Harmonic {
        let way = f64::from(frame) / f64::from(self.frames() - 1);
        let number = f64::from(k);
        let sine = |level: f64| [0.0, level];
        let is_odd = k % 2 == 1;
        match self {
            Self::Shapes => sine(match frame {
                0 if k == 1 => 1.0,
                1 if k % 4 == 1 => 1.0 / (number * number),
                1 if is_odd => -1.0 / (number * number),
                2 => 1.0 / number,
                3 if is_odd => 1.0 / number,
                _ => 0.0,
            }),
            // The part of the turn that the pulse is up for is a half at first.
            Self::Pulse => [libm::sin(PI * number * (0.5 - 0.45 * way)) / number, 0.0],
            Self::Vowels => sine(
                formants(way).iter().fold(0.0, |level, formant| {
                    // How far a resonance lets the harmonic through.
                    let ratio = number * VOICE / formant.hertz;
                    level + formant.level / libm::hypot(1.0 - ratio * ratio, ratio / formant.q)
                }) / number,
            ),
            // The levels of frequency modulation. See J. M. Chowning, "The synthesis of
            // complex audio spectra by means of frequency modulation", 1973.
            Self::Bells => sine(match (k % 5, i32::try_from(k / 5).unwrap_or(i32::MAX)) {
                (1, above) => libm::jn(above, 4.0 * way),
                // What would be below 0 comes back upside down.
                (4, above) => -libm::jn(-(above + 1), 4.0 * way),
                _ => 0.0,
            }),
            Self::Organ => {
                let drawbar = (0_u32..).zip(DRAWBARS).find(|&(_, bar)| bar == k);
                sine(f64::from(drawbar.is_some_and(|(i, _)| i <= frame)))
            }
            // A sine that is held for a while at each step gets the harmonics next to every
            // multiple of the number of steps, and all of them a bit late.
            Self::Digital => {
                let steps = 24 - frame;
                if k % steps != 1 && k % steps != steps - 1 {
                    return [0.0; 2];
                }
                let (sin, cos) = libm::sincos(PI * number / f64::from(steps));
                let level = sin / number;
                if k % steps == 1 {
                    [-level * sin, level * cos]
                } else {
                    [level * sin, -level * cos]
                }
            }
        }
    }
}
