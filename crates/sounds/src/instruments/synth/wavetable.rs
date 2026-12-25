//! Waves that are drawn once and then read again and again.
//!
//! A wave with sharp edges has overtones without end. Those above half the sample rate would
//! be heard as lower tones that have nothing to do with the note, which is known as aliasing.
//! Each wave is therefore drawn many times, each time with fewer overtones, and a note reads
//! the fullest one that has room. See A. Franck and V. Välimäki, [*Higher-order integrated wavetable
//! synthesis*](https://dafx.de/paper-archive/details/eMuuLnjIw_6QZaH6648r0w), for this and
//! for other ways to do it.

use std::{array, f64::consts::TAU};

use crate::dsp::{Lagrange, whole};

/// Overtones in the fullest version of a wave, with the note itself. This is all that can be
/// heard of a note at 20 Hz.
pub(super) const HARMONICS: u32 = 1024;

/// How many versions there are for each octave. The overtones that the next one leaves out
/// are never lower than 17 kHz, however many octaves the note is up.
const VERSIONS: f64 = 3.0;

/// The part of its range from which a version starts to fade into the next one. A note that
/// slides then never loses an overtone all at once, which would click.
const FADE: f64 = 0.9;

/// The fewest points that a wave is drawn with for each of its harmonics. Reading between them
/// adds tones that don't belong there, and with this many they are 80 dB quieter than the note.
const POINTS_PER_HARMONIC: usize = 8;

/// The fewest and the most points that a wave is drawn with. Above 512 harmonics, there are only 4
/// to 8 for each of them. That is enough, because the highest overtones of a low note are quiet.
const FEWEST_POINTS: usize = 1024;
const MOST_POINTS: usize = 4096;

/// How many points are read around a place between two of them.
const READ: usize = 4;

/// How much there is of a harmonic, as a cosine and as a sine.
pub(super) type Harmonic = [f64; 2];

/// Some waves in a row, which are called frames. A note can be anywhere between two of them.
pub(super) struct Wavetable {
    frames: usize,
    /// From the fullest to the one that only has the note itself.
    versions: Vec<Version>,
}

/// All frames with a limited number of harmonics.
struct Version {
    /// The highest pitch that has room for all of them, in turns per sample.
    highest: f64,
    /// How many points a frame is drawn with, which is a power of two.
    points: f64,
    /// The points that are stored for each frame. The last ones are the first ones again, so
    /// that reading never has to start over in the middle.
    stride: usize,
    samples: Vec<f32>,
}

/// A place in the row of frames.
#[derive(Clone, Copy)]
pub(super) struct WavePosition {
    frame: usize,
    /// How far it is to the next frame, from 0 to 1.
    way: f64,
}

impl Wavetable {
    /// Draws the frames, each given by its harmonics from the note itself upwards. Every
    /// frame gets the same peak, which is full level.
    pub(super) fn new(frames: &[Vec<Harmonic>]) -> Self {
        let harmonics = (0_u32..).map(|version| {
            let octaves = f64::from(version) / VERSIONS;
            whole(f64::from(HARMONICS) / libm::exp2(octaves))
        });
        let mut harmonics: Vec<_> = harmonics.take_while(|&count| count > 0).collect();
        harmonics.dedup();
        let mut versions: Vec<_> = harmonics
            .into_iter()
            .map(|count| Version::new(frames, count))
            .collect();
        for frame in 0..frames.len() {
            let peak = versions[0].frame(frame).iter();
            let peak = peak.fold(0.0, |peak: f32, sample| peak.max(sample.abs()));
            for version in &mut versions {
                for sample in version.frame(frame) {
                    *sample /= peak;
                }
            }
        }
        Self {
            frames: frames.len(),
            versions,
        }
    }

    /// A place by how far it is from the first frame to the last, from 0 to 1.
    pub(super) fn place(&self, position: f64) -> WavePosition {
        #[expect(clippy::cast_precision_loss, reason = "there are few frames")]
        let place = position * (self.frames - 1) as f64;
        // The last frame is the end of the way from the one before.
        let frame = whole(place).min(self.frames - 2);
        #[expect(clippy::cast_precision_loss, reason = "there are few frames")]
        let way = place - frame as f64;
        WavePosition { frame, way }
    }

    /// The height of the wave after a part of a turn, from 0 to just below 1.
    ///
    /// `step` is how much of a turn goes by in a sample. The version that was read last is
    /// kept in `version`, because the next one is seldom another.
    pub(super) fn read(
        &self,
        version: &mut usize,
        turn: f64,
        step: f64,
        place: WavePosition,
    ) -> f64 {
        let highest = |version: usize| self.versions[version].highest;
        while *version < self.versions.len() && step >= highest(*version) {
            *version += 1;
        }
        while *version > 0 && step < highest(*version - 1) {
            *version -= 1;
        }
        // Above half the sample rate, the samples would describe a lower tone instead.
        let Some(this) = self.versions.get(*version) else {
            return 0.0;
        };
        let height = this.read(turn, place);
        if step <= this.highest * FADE {
            return height;
        }
        let faded = (step / this.highest - FADE) / (1.0 - FADE);
        let next = self.versions.get(*version + 1);
        let next = next.map_or(0.0, |next| next.read(turn, place));
        height + (next - height) * faded
    }
}

impl Version {
    fn new(frames: &[Vec<Harmonic>], harmonics: usize) -> Self {
        let points = (POINTS_PER_HARMONIC * harmonics).next_power_of_two();
        let points = points.clamp(FEWEST_POINTS, MOST_POINTS);
        #[expect(clippy::cast_precision_loss, reason = "both are small")]
        let circle = (0..points).map(|i| libm::sincos(TAU * i as f64 / points as f64));
        let circle: Vec<_> = circle.collect();
        let samples = frames.iter().flat_map(|spectrum| {
            let wave = draw(&spectrum[..harmonics], &circle);
            let around = |i| wave[(i + points - 1) % points];
            (0..points + READ - 1).map(around).collect::<Vec<_>>()
        });
        #[expect(clippy::cast_precision_loss, reason = "both are small")]
        Self {
            highest: 0.5 / harmonics as f64,
            points: points as f64,
            stride: points + READ - 1,
            samples: samples.collect(),
        }
    }

    fn frame(&mut self, frame: usize) -> &mut [f32] {
        &mut self.samples[frame * self.stride..][..self.stride]
    }

    fn read(&self, turn: f64, WavePosition { frame, way }: WavePosition) -> f64 {
        let point = turn * self.points;
        let from = whole(point);
        #[expect(clippy::cast_precision_loss, reason = "there are few points")]
        let between = Lagrange::<READ>::new(point - from as f64);
        let read = |frame: usize| {
            let points = &self.samples[frame * self.stride + from..][..READ];
            between.read(array::from_fn(|i| f64::from(points[i])))
        };
        let height = read(frame);
        if way == 0.0 {
            return height;
        }
        height + (read(frame + 1) - height) * way
    }
}

/// Draws one turn of a wave. `circle` holds the sine and the cosine at each of the points that
/// it is drawn with, and their number must be a power of two.
///
/// This is a fast Fourier transform. See J. O. Smith, [*Mathematics of the Discrete Fourier
/// Transform*](https://ccrma.stanford.edu/~jos/mdft/Fast_Fourier_Transform_FFT.html).
fn draw(harmonics: &[Harmonic], circle: &[(f64, f64)]) -> Vec<f32> {
    let shift = usize::BITS - circle.len().ilog2();
    let mut values = vec![[0.0; 2]; circle.len()];
    for (i, harmonic) in harmonics.iter().enumerate() {
        values[(i + 1).reverse_bits() >> shift] = *harmonic;
    }
    let mut half = 1;
    while half < circle.len() {
        let angles = circle.iter().step_by(circle.len() / (2 * half));
        for part in values.chunks_exact_mut(2 * half) {
            let (first, second) = part.split_at_mut(half);
            for ((first, second), (sin, cos)) in first.iter_mut().zip(second).zip(angles.clone()) {
                let ([a, b], [c, d]) = (*first, *second);
                // A cosine and a sine, both turned by the same angle.
                let (c, d) = (c * cos + d * sin, d * cos - c * sin);
                *first = [a + c, b + d];
                *second = [a - c, b - d];
            }
        }
        half *= 2;
    }
    #[expect(clippy::cast_possible_truncation, reason = "this is precise enough")]
    values
        .into_iter()
        .map(|[height, _]| height as f32)
        .collect()
}
