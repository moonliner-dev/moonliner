//! Smoothing a value that can jump.

use moonliner_engine::{BLOCK, SAMPLE_RATE};

/// Follows a value that can jump, and takes a moment to get there.
///
/// A knob in a score can jump, and a sound that jumps with it clicks. This follows it exactly,
/// unless it moves faster than anybody could hear. It then arrives a little later. This is known as
/// a slew limiter.
#[derive(Clone)]
pub(crate) struct Follower {
    /// How far it can get in one sample.
    furthest: f64,
    /// Where it is. It starts wherever the value is.
    now: Option<f64>,
}

impl Follower {
    /// Follows a value that is always in this range. A jump from one end of it to the other takes
    /// this many seconds, and a smaller one takes a part of that.
    pub(crate) fn new([lowest, highest]: [f64; 2], seconds: f64) -> Self {
        Self {
            furthest: (highest - lowest) / (seconds * f64::from(SAMPLE_RATE)),
            now: None,
        }
    }

    pub(crate) fn follow(&mut self, values: &mut [f64; BLOCK]) {
        let mut now = self.now.unwrap_or(values[0]);
        for value in values {
            let way = *value - now;
            if way.abs() > self.furthest {
                *value = now + self.furthest.copysign(way);
            }
            now = *value;
        }
        self.now = Some(now);
    }
}
