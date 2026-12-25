//! Repeating a part of a recording.

use std::f64::consts::FRAC_PI_2;

use moonliner_engine::Frame;

/// How a loop goes on when it gets to its end.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Way {
    /// From its start.
    Forward,
    /// Backwards, and then forwards again.
    PingPong,
}

/// A part of a recording that repeats for as long as it is needed.
pub(super) struct Repeat {
    way: Way,
    start: usize,
    end: usize,
    /// What is played in place of the end of the loop, so that it leads into the start.
    seam: Vec<Frame>,
}

impl Repeat {
    /// `crossfade` is how many samples the end takes to turn into what comes before the start.
    /// There can't be more of them than that, or than there are in the loop.
    pub(super) fn new(
        recording: &[[f32; 2]],
        way: Way,
        [start, end]: [usize; 2],
        crossfade: usize,
    ) -> Self {
        let length = match way {
            Way::Forward => crossfade.min(start).min(end - start),
            Way::PingPong => 0,
        };
        let last = |end: usize| {
            recording[end - length..end]
                .iter()
                .map(|frame| frame.map(f64::from))
        };
        Self {
            way,
            start,
            end,
            seam: crossfaded(last(end), last(start), length),
        }
    }

    /// Where the recording is no longer played as it is.
    pub(super) fn first_change(&self) -> usize {
        self.end - self.seam.len()
    }

    /// The frame that is heard at a place in the recording, if that went on for good.
    pub(super) fn frame(&self, recording: &[[f32; 2]], place: usize) -> Frame {
        let length = self.end - self.start;
        let place = match (place.checked_sub(self.end), self.way) {
            (None, _) => place,
            (Some(past), Way::Forward) => self.start + past % length,
            (Some(past), Way::PingPong) => {
                let past = past % (2 * length);
                if past < length {
                    self.end - 1 - past
                } else {
                    self.start + past - length
                }
            }
        };
        match place.checked_sub(self.first_change()) {
            Some(place) if place < self.seam.len() => self.seam[place],
            _ => recording[place].map(f64::from),
        }
    }
}

/// Turns one sound into another, and keeps the level while it does.
///
/// Two sounds that are alike add up to twice the level, and others to twice the power. How alike
/// they are says how much is right. See M. Fink, M. Holters and U. Zölzer, [*Signal-matched
/// power-complementary cross-fading and dry-wet
/// mixing*](https://dafx.de/paper-archive/details/gUO-U6xEDk0Z_m4S-PivJQ).
fn crossfaded(
    from: impl Iterator<Item = Frame> + Clone,
    to: impl Iterator<Item = Frame> + Clone,
    length: usize,
) -> Vec<Frame> {
    let pairs = from.zip(to);
    let (mut product, mut powers) = (0.0, [0.0; 2]);
    for (from, to) in pairs.clone() {
        for (from, to) in from.into_iter().zip(to) {
            product += from * to;
            powers[0] += from * from;
            powers[1] += to * to;
        }
    }
    // Where one of them is silent, nothing adds up.
    let likeness = product / (powers[0] * powers[1]).sqrt().max(f64::MIN_POSITIVE);
    // Sounds that cancel each other out can't be made louder than they are.
    let likeness = likeness.max(0.0);
    let steps = (1_u32..).map(f64::from);
    #[expect(clippy::cast_precision_loss, reason = "it is far below 2^52")]
    let whole = length as f64 + 1.0;
    let frames = pairs.zip(steps).map(|((from, to), step)| {
        let (rise, fall) = libm::sincos(FRAC_PI_2 * step / whole);
        let level = 1.0 / (1.0 + 2.0 * rise * fall * likeness).sqrt();
        [0, 1].map(|side| (from[side] * fall + to[side] * rise) * level)
    });
    frames.collect()
}
