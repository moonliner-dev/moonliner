//! What oscillator b does to the wave of oscillator a.

use std::{f64::consts::TAU, mem};

use moonliner_engine::{BLOCK, Settings};

use super::{
    dial::RoutedDial,
    oscillator::{Oscillator, OscillatorBlock, Reader},
    routing::{Source, Sources},
    wavetable::Wavetable,
};
use crate::{
    controls::Dial,
    dsp::{FAST_BLOCK, TIMES, slower},
};

/// How far along the wave its slope is measured, as a part of a sample.
const NEARBY: f64 = 0.01;

/// The knobs that let oscillator b change oscillator a.
#[derive(Clone)]
pub(super) struct Modulation {
    frequency: RoutedDial,
    ring: Dial,
    has_sync: bool,
}

/// What oscillator b does in one block.
pub(super) struct Modulator {
    /// The wave of b.
    heights: [f64; FAST_BLOCK],
    /// For each sample in which b starts a new turn, how long ago that was in samples.
    restarts: [Option<f64>; FAST_BLOCK],
    /// How much of a turn of b goes by in a sample that is heard.
    steps: [f64; BLOCK],
    frequencies: [f64; BLOCK],
    rings: [f64; BLOCK],
    has_sync: bool,
}

impl Modulation {
    pub(super) fn new(settings: &mut Settings<'_>) -> Self {
        Self {
            frequency: RoutedDial::plain(
                settings,
                &Source::ALL,
                "fmAmount",
                "How far oscillator b pushes the wave of a back and forth, where 1 is a whole \
                 turn. This is known as frequency modulation, and 0.16 is a modulation index of 1. \
                 b needs no level for it. The tone is harmonic if b is a whole number of times as \
                 high as a: `bSemitones` at 12 is 2:1 and 19.02 is 3:1.",
                0.0,
                0.0..=1.0,
            ),
            ring: Dial::new(
                settings,
                "ringAmount",
                "How much oscillator a is multiplied by b, which is known as ring modulation. b \
                 needs no level for it.",
                0.0,
                0.0..=1.0,
            ),
            has_sync: settings.choice(
                "sync",
                "Whether oscillator a starts its wave again with every turn of b. Its pitch then \
                 changes the colour of the sound, and b sets the pitch.",
                &[("off", false), ("on", true)],
            ),
        }
    }

    /// Whether it does anything at all.
    pub(super) fn is_used(&self) -> bool {
        self.has_sync || !self.frequency.is_off() || self.ring.range() != (0.0..=0.0)
    }

    /// Lets oscillator b play the next block for a, at the higher rate.
    pub(super) fn listen_to(
        &mut self,
        b: &mut Oscillator,
        block: &OscillatorBlock,
        sources: &mut Sources<'_>,
    ) -> Modulator {
        let (waves, reader) = b.middle();
        let (mut heights, mut restarts) = ([0.0; FAST_BLOCK], [None; FAST_BLOCK]);
        for (sample, (height, restart)) in heights.iter_mut().zip(&mut restarts).enumerate() {
            let i = sample / usize::from(TIMES);
            let step = block.steps[i];
            let ago = reader.turn / slower(step);
            *restart = (ago < 1.0).then_some(ago);
            *height = reader.read(waves, step, block.phases[i], block.places[i]);
            reader.advance(slower(step));
        }
        Modulator {
            heights,
            restarts,
            steps: block.steps,
            frequencies: self.frequency.values(sources),
            rings: self.ring.values(sources.phrase.start),
            has_sync: self.has_sync,
        }
    }
}

impl Modulator {
    pub(super) fn has_sync(&self) -> bool {
        self.has_sync
    }

    /// The height of a wave of oscillator a in a sample of the block. `step` is how much of its
    /// turn goes by in a sample that is heard. `late` holds the sample that comes out next if there
    /// is sync.
    pub(super) fn modulate(
        &self,
        reader: &mut Reader,
        late: &mut f64,
        waves: &Wavetable,
        a: &OscillatorBlock,
        step: f64,
        sample: usize,
    ) -> f64 {
        let i = sample / usize::from(TIMES);
        let (phase, place) = (a.phases[i], a.places[i]);
        // Pushing the wave is the same as changing its frequency. See J. M. Chowning, [*The
        // synthesis of complex audio spectra by means of frequency
        // modulation*](https://web.eecs.umich.edu/~fessler/course/100/misc/chowning-73-tso.pdf).
        let pushed = phase + 1.0 + self.frequencies[i] * self.heights[sample];
        // The wave gets this much faster at times, and then has room for fewer overtones.
        let fastest = step + TAU * self.frequencies[i] * self.steps[i];
        let room = step.max(slower(fastest));
        let read = |reader: &mut Reader| reader.read(waves, room, pushed, place);

        let mut height = read(reader);
        if self.has_sync {
            if let Some(ago) = self.restarts[sample] {
                height = restart(reader, late, slower(step), ago, read);
            }
            // The sample before a jump has to know about it, so all of them come out one later.
            height = mem::replace(late, height);
        }
        height * (1.0 + self.rings[i] * (self.heights[sample] - 1.0))
    }
}

/// Starts the wave again a part of a sample `ago`, and returns the height that it now has.
/// `step` is how much of a turn goes by in a sample.
///
/// A wave that jumps or that has a corner has overtones without end. Both are made a little
/// rounder on each side, which takes away most of the overtones that there is no room for. The
/// polynomials are known as `PolyBLEP` and `PolyBLAMP`. See F. Esqueda, V. Välimäki and S. Bilbao,
/// [*Rounding corners with BLAMP*](https://dafx.de/paper-archive/details/xRM0GiuF-JmeN0_aaP9VNg).
fn restart(
    reader: &mut Reader,
    late: &mut f64,
    step: f64,
    ago: f64,
    read: impl Fn(&mut Reader) -> f64,
) -> f64 {
    let turn = ago * step;
    let end = reader.turn + 1.0 - turn;
    let mut height = |turn| {
        reader.turn = turn;
        read(reader)
    };
    let (before, after) = (height(end), height(0.0));
    let jump = after - before;
    let slopes = [
        before - height(end - NEARBY * step),
        height(NEARBY * step) - after,
    ];
    let corner = (slopes[1] - slopes[0]) / NEARBY;

    // How far each parabola and each cubic reaches is one sample to both sides.
    let left = 1.0 - ago;
    let height = height(turn) - jump * left * left / 2.0 + corner * left * left * left / 6.0;
    *late += jump * ago * ago / 2.0 + corner * ago * ago * ago / 6.0;
    height
}
