//! Pressing a sound until it changes its shape, which is known as waveshaping.

use std::f64::consts::LN_2;

use moonliner_engine::{Block, Effect, Frame, Settings, Time, samples};

use crate::{
    controls::Dial,
    dsp::{FixedDelay, OnePole, Oversampler, crossfade},
};

/// Where a filter starts to take away what never goes up and down, in hertz. A sound that is
/// pressed more on one side than on the other gets such a part, which is known as a DC offset and
/// costs loudness.
const RUMBLE: f64 = 10.0;

/// Makes the sound louder than there is room for, which adds overtones.
pub(crate) struct Distortion {
    drive: Dial,
    /// The same for the sound that comes out, which went in a little earlier.
    drive_out: Dial,
    high_cut: Dial,
    gain: Dial,
    mix: Dial,
    oversampler: Oversampler,
    press: Press,
    below_rumble: OnePole<2>,
    below_high_cut: OnePole<2>,
    /// Keeps the sound that went in until its distortion comes out.
    dry: FixedDelay<Frame>,
}

impl Distortion {
    pub(crate) fn new(settings: &mut Settings<'_>) -> Self {
        let shape = settings.choice(
            "shape",
            "What happens to a sound that is too loud. \"soft\" gets thick and warm, \"tube\" \
             also adds octaves, \"hard\" is harsh and buzzes, and \"fold\" gets metallic and \
             changes with the level.",
            &[
                ("soft", Shape::Soft),
                ("tube", Shape::Tube),
                ("hard", Shape::Hard),
                ("fold", Shape::Fold),
            ],
        );
        let drive = Dial::gain(
            settings,
            "driveDb",
            "How far the sound is pushed into the shape. Up to 6 only its peaks change, 12 \
                 is clearly distorted, and from 24 up little of the original is left. Half of it \
                 is taken off again, so that the sound gets denser rather than louder.",
            12.0,
            0.0..=48.0,
        );
        Self {
            drive_out: drive.clone(),
            drive,
            high_cut: Dial::ratio(
                settings,
                "highCutHz",
                "Takes away what is above this, once the sound is distorted. Lower it if the sound \
                 fizzes.",
                8000.0,
                200.0..=20_000.0,
            ),
            gain: Dial::gain(
                settings,
                "gainDb",
                "Turns the distorted sound up or down.",
                0.0,
                -96.0..=24.0,
            ),
            mix: Dial::new(
                settings,
                "mix",
                "How much of the result is distorted. Below 1 the clean sound is heard as well, \
                 which keeps the bass and the punch.",
                1.0,
                0.0..=1.0,
            ),
            oversampler: Oversampler::new(),
            press: Press::new(shape),
            below_rumble: OnePole::new(),
            below_high_cut: OnePole::new(),
            dry: FixedDelay::new(Oversampler::LATENCY.into()),
        }
    }
}

impl Effect for Distortion {
    fn process(&mut self, start: Time, audio: &mut Block, _: Option<&Block>) {
        let drives = self.drive.values(start);
        let out = start - self.latency();
        let (high_cuts, gains) = (self.high_cut.values(out), self.gain.values(out));
        let drives_out = self.drive_out.values(out);
        let mixes = self.mix.values(out);
        for (i, frame) in audio.iter_mut().enumerate() {
            let louder = frame.map(|sample| sample * drives[i]);
            let press = &mut self.press;
            let pressed = self
                .oversampler
                .process(louder, |frame| press.process(frame));
            let below = self.below_rumble.below(pressed, RUMBLE);
            let level = [0, 1].map(|side| pressed[side] - below[side]);
            // Half of the decibels is the root.
            let loudness = gains[i] / drives_out[i].sqrt();
            let wet = self.below_high_cut.below(level, high_cuts[i]);
            let dry = self.dry.process(*frame);
            *frame = crossfade(dry, wet.map(|sample| sample * loudness), mixes[i]);
        }
    }

    fn latency(&self) -> Time {
        Oversampler::LATENCY.into()
    }

    fn tail(&self) -> Time {
        // The lowest of the filters needs this long to get 60 dB quieter.
        samples(1.1 / RUMBLE)
    }
}

/// How loud a sound comes out, by how loud it goes in. A quiet sound stays as it is in all of
/// them.
#[derive(Clone, Copy)]
enum Shape {
    /// Presses the sound more and more as it gets louder.
    Soft,
    /// Presses one half of the wave earlier than the other, as a single tube does. This also
    /// adds the overtones that are octaves.
    Tube,
    /// Cuts off all that is above full level.
    Hard,
    /// Folds what is above full level back down, again and again.
    Fold,
}

impl Shape {
    fn height(self, x: f64) -> f64 {
        match self {
            Self::Tube if x < 0.0 => libm::tanh(2.0 * x) / 2.0,
            Self::Soft | Self::Tube => libm::tanh(x),
            Self::Hard => x.clamp(-1.0, 1.0),
            Self::Fold => libm::sin(x),
        }
    }

    /// The area below the curve from 0 to `x`.
    fn area(self, x: f64) -> f64 {
        match self {
            Self::Tube if x < 0.0 => Self::Soft.area(2.0 * x) / 4.0,
            // The logarithm of the hyperbolic cosine, which itself would be too large.
            Self::Soft | Self::Tube => x.abs() + libm::log1p(libm::exp(-2.0 * x.abs())) - LN_2,
            Self::Hard if x.abs() < 1.0 => x * x / 2.0,
            Self::Hard => x.abs() - 0.5,
            Self::Fold => 1.0 - libm::cos(x),
        }
    }
}

/// Gives a sound another shape, for each speaker.
///
/// It doesn't press each sample by itself, but takes the average of all that the curve does on
/// the way from one sample to the next. This takes away most of the overtones that would come
/// back as other tones, and is known as antiderivative anti-aliasing. See J. D. Parker, V.
/// Zavalishin and E. Le Bivic, [*Reducing the aliasing of nonlinear waveshaping using
/// continuous-time convolution*](https://dafx.de/paper-archive/details/vem_XXF5qBbfiWOH2RVVAA).
struct Press {
    shape: Shape,
    /// The last sample, and its area.
    last: [(f64, f64); 2],
}

impl Press {
    fn new(shape: Shape) -> Self {
        Self {
            shape,
            last: [(0.0, 0.0); 2],
        }
    }

    fn process(&mut self, mut frame: Frame) -> Frame {
        for (sample, last) in frame.iter_mut().zip(&mut self.last) {
            let now = (*sample, self.shape.area(*sample));
            let step = now.0 - last.0;
            // Two areas that are almost the same say little about their difference. The curve is
            // almost straight on such a short way, so the middle of it will do.
            *sample = if step.abs() < 1e-3 {
                self.shape.height(f64::midpoint(now.0, last.0))
            } else {
                (now.1 - last.1) / step
            };
            *last = now;
        }
        frame
    }
}
