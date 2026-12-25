//! The sound of a room.
//!
//! This is a feedback delay network, as in J.-M. Jot and A. Chaigne, [*Digital delay networks
//! for designing artificial
//! reverberators*](https://aes2.org/publications/elibrary-page/?id=5663). The sound goes
//! round and round in delay lines of different lengths. After every round, each line gets a
//! part of what comes out of all the others. There are soon so many echoes that nobody can
//! hear them one by one.

use std::{
    array,
    f64::consts::{LN_10, TAU},
};

use moonliner_engine::{Block, Effect, Frame, SAMPLE_RATE, Settings, Time, samples};

use crate::{
    controls::Dial,
    dsp::{
        FLAT_Q, FilterShape, FixedDelay, Line, Memo, OnePole, StateVariable, Tap, UNTIL_SILENT,
        blend, open_to, or_silence, warp, widen,
    },
};

const LINES: usize = 16;

/// One sample for each line.
type Lines = [f64; LINES];

/// Seconds that the shortest and the longest line hold the sound back, in a room of size 1.
/// All of them together hold almost a second. A room that is as long as that has a tone of
/// its own at almost every whole number of hertz, so none of them stands out.
const ROOM: [f64; 2] = [0.03, 0.09];

/// The same for the lines before the room, which turn each sound into 16 and then into 256.
const DIFFUSERS: [[f64; 2]; 2] = [[0.0005, 0.008], [0.001, 0.02]];

/// The lines of the room get longer and shorter by this many samples, this often in a second.
/// The tones of the room then never stand still, so a long reverb doesn't sound like metal.
/// Pitches move by a thousandth at most, which nobody hears.
const DRIFT: f64 = 8.0;
const DRIFT_HERTZ: f64 = 0.8;

/// How many samples ago the middle of the drift is if it goes as far as the newest sound that
/// a line can play.
const MIDDLE: u8 = 11;

/// Puts the sound into a room.
pub(crate) struct Reverb {
    /// Seconds until the sound is 60 dB quieter, which is known as RT60.
    decay: Dial,
    /// Where the sound fades twice as fast. What is above, or below, fades even faster.
    faster_above: Dial,
    faster_below: Dial,
    low_cut: Dial,
    width: Dial,
    mix: Dial,
    /// Seconds until the end of a sound has gone through all lines once.
    delay: f64,
    pre_delay: FixedDelay<Frame>,
    high_pass: StateVariable,
    diffusers: [Diffuser; 2],
    room: [Line<1>; LINES],
    /// How long each line of the room is, in samples.
    lengths: [u16; LINES],
    absorption: Memo<[f64; 3], Absorption>,
    highs: OnePole<LINES>,
    lows: OnePole<LINES>,
}

impl Reverb {
    pub(crate) fn new(settings: &mut Settings<'_>) -> Self {
        let decay = Dial::ratio(
            settings,
            "decaySeconds",
            "How long the room rings, until it is 60 dB quieter. 0.5 is a small room, 2 is a \
             hall, and from 5 up it is a cathedral that blurs all notes into each other.",
            2.0,
            0.1..=20.0,
        );
        // Both need memory, so they can't move.
        let size = settings.fixed(
            "size",
            "How large the room is. A small one is dense and close, and a large one is open and \
             takes longer to fill. It doesn't change how long the room rings.",
            1.0,
            0.3..=2.0,
        );
        let pre_delay = settings.fixed(
            "preDelaySeconds",
            "How long the room waits before it answers. At 0.02 or more, the start of each note \
             stays clear, which suits a voice.",
            0.02,
            0.0..=0.5,
        );
        let lengths = lengths(ROOM, size);
        let longest = [ROOM, DIFFUSERS[0], DIFFUSERS[1]].map(|[_, longest]| longest);
        Self {
            decay,
            low_cut: Dial::ratio(
                settings,
                "lowCutHz",
                "Keeps what is below this out of the room, so that a kick or a bass doesn't \
                 rumble on. Lower it for thunder.",
                150.0,
                20.0..=2000.0,
            ),
            faster_above: Dial::ratio(
                settings,
                "fasterDecayAboveHz",
                "Where the highs ring only half as long as the rest, and shorter still above \
                 that. Low values sound like a room full of curtains, and high ones like tiles.",
                6000.0,
                500.0..=20_000.0,
            ),
            faster_below: Dial::ratio(
                settings,
                "fasterDecayBelowHz",
                "Where the lows ring only half as long as the rest, and shorter still below \
                 that. Raise it if a long reverb gets boomy.",
                100.0,
                20.0..=1000.0,
            ),
            width: Dial::new(
                settings,
                "width",
                "How far the room spreads around the listener. At 0 it comes from the middle, \
                 and at 1 it is all around.",
                1.0,
                0.0..=1.0,
            ),
            mix: Dial::new(
                settings,
                "mix",
                "How loud the room is. Up to 0.5 it is added to the sound that came in, which \
                 only then gets quieter. On a bus, set it to 1.",
                0.25,
                0.0..=1.0,
            ),
            delay: pre_delay + size * longest.iter().sum::<f64>(),
            pre_delay: FixedDelay::new(usize::try_from(samples(pre_delay)).unwrap_or(0)),
            high_pass: StateVariable::new(),
            diffusers: DIFFUSERS.map(|range| Diffuser::new(range, size)),
            room: lengths.map(|length| Line::new(f64::from(length) + DRIFT)),
            lengths,
            absorption: Memo::new(),
            highs: OnePole::new(),
            lows: OnePole::new(),
        }
    }

    /// What comes out of the lines of the room.
    fn echoes(&self, now: Time) -> Lines {
        let turns = DRIFT_HERTZ * f64::from(now) / f64::from(SAMPLE_RATE);
        let (sin, cos) = libm::sincos(TAU * turns);
        // A quarter of a turn from line to line, so that not all get longer together.
        let taps = [sin, cos, -sin, -cos].map(|way| Tap::new(f64::from(MIDDLE) + DRIFT * way));
        array::from_fn(|i| {
            let samples = usize::from(self.lengths[i]) - usize::from(MIDDLE);
            self.room[i].read_before(&taps[i % taps.len()], samples)[0]
        })
    }
}

impl Effect for Reverb {
    fn process(&mut self, start: Time, audio: &mut Block, _: Option<&Block>) {
        let (decays, low_cuts) = (self.decay.values(start), self.low_cut.values(start));
        let above = self.faster_above.values(start);
        let below = self.faster_below.values(start);
        let (widths, mixes) = (self.width.values(start), self.mix.values(start));
        for ((i, frame), now) in audio.iter_mut().enumerate().zip(start..) {
            let absorption = self
                .absorption
                .get([decays[i], above[i], below[i]], |settings| {
                    Absorption::new(settings, self.lengths)
                });

            let input = self.pre_delay.process(*frame);
            let input = self
                .high_pass
                .process(input, FilterShape::HighPass, low_cuts[i], FLAT_Q);
            // The left speaker goes into every other line, and the right one into the rest.
            let mut sound = array::from_fn(|line| input[line % 2] * absorption.loudness);
            for diffuser in &mut self.diffusers {
                sound = diffuser.process(sound);
            }

            let echoes = self.echoes(now);
            let echoes = array::from_fn(|line| echoes[line] * absorption.gains[line]);
            let without_highs = self.highs.below_each(echoes, absorption.highs);
            let only_lows = self.lows.below_each(without_highs, absorption.lows);
            let echoes = scatter(array::from_fn(|line| without_highs[line] - only_lows[line]));
            for (sound, echo) in sound.iter_mut().zip(echoes) {
                *sound = or_silence(*sound + echo);
            }
            for (line, sound) in self.room.iter_mut().zip(sound) {
                line.write([sound]);
            }

            // Every line now has a part of all the others in it, and no two have the same.
            let room = widen([sound[0], sound[1]], widths[i]);
            *frame = blend(*frame, room, mixes[i]);
        }
    }

    fn tail(&self) -> Time {
        // The decay is the time for 60 dB, which is a factor of 1000.
        let decays = UNTIL_SILENT / (3.0 * LN_10);
        samples(self.delay + decays * self.decay.range().end())
    }
}

/// Turns one sound into many that are close together, but adds nothing after them.
struct Diffuser([FixedDelay<f64>; LINES]);

impl Diffuser {
    fn new(range: [f64; 2], size: f64) -> Self {
        Self(lengths(range, size).map(|length| FixedDelay::new(length.into())))
    }

    fn process(&mut self, sound: Lines) -> Lines {
        let mut lines = self.0.iter_mut().zip(sound);
        scatter(array::from_fn(|_| {
            lines
                .next()
                .map_or(0.0, |(line, sample)| line.process(sample))
        }))
    }
}

/// What is left of the sound after each line.
#[derive(Clone, Copy)]
struct Absorption {
    gains: Lines,
    /// How far the filters are open that take away highs and lows.
    highs: Lines,
    lows: Lines,
    /// Makes a click ring with as much power as it had, however long it takes to fade. It has to
    /// be used on the way in. On the way out, a decay that gets shorter would turn up all that
    /// still rings.
    loudness: f64,
}

impl Absorption {
    fn new([decay, above, below]: [f64; 3], lengths: [u16; LINES]) -> Self {
        // The sound gets 60 dB quieter, which is a factor of 1000, in the time of the decay.
        let gains = lengths.map(|length| {
            let seconds = f64::from(length) / f64::from(SAMPLE_RATE);
            libm::exp(-3.0 * LN_10 * seconds / decay)
        });
        // A filter whose cutoff is `reach` times higher than a frequency takes away as much of
        // it as the gain does, so that it fades twice as fast.
        let reaches = gains.map(|gain| 1.0 / (1.0 / (gain * gain) - 1.0).sqrt());
        let kept: f64 = gains.iter().map(|gain| gain * gain / 16.0).sum();
        Self {
            gains,
            highs: reaches.map(|reach| open_to(warp(above) * reach)),
            lows: reaches.map(|reach| open_to(warp(below) / reach)),
            loudness: (1.0 - kept).sqrt(),
        }
    }
}

/// Gives every line an equal part of all the others, and keeps the power as it is.
///
/// This multiplies the lines by a Hadamard matrix, in the way of a fast Fourier transform.
fn scatter(mut lines: Lines) -> Lines {
    for step in [1, 2, 4, 8] {
        for i in (0..LINES).filter(|i| i & step == 0) {
            let (first, second) = (lines[i], lines[i + step]);
            lines[i] = first + second;
            lines[i + step] = first - second;
        }
    }
    lines.map(|sample| sample / 4.0)
}

/// How many samples each line is long. Each is longer than the one before by the same ratio.
fn lengths([shortest, longest]: [f64; 2], size: f64) -> [u16; LINES] {
    // There are 15 steps from the first line to the last.
    let ratio = libm::pow(longest / shortest, 1.0 / 15.0);
    let mut seconds = shortest * size;
    array::from_fn(|_| {
        let length = u16::try_from(samples(seconds)).unwrap_or(0);
        seconds *= ratio;
        length
    })
}
