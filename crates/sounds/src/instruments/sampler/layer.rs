//! Recordings that sound together.

use std::f64::consts::FRAC_PI_2;

use moonliner_engine::{BLOCK, Block};

use super::{player::Player, speed};
use crate::{
    controls::TURN,
    dsp::{Follower, Memo, hertz},
};

/// A recording that a voice plays, and how loud it is there.
pub(super) struct Layer {
    player: Player,
    /// The pitch in hertz that is heard in the recording.
    root: f64,
    gain: f64,
    share: Share,
    shares: Memo<f64, f64>,
    follower: Follower,
}

/// The velocities at which a recording is heard.
#[derive(Clone, Copy)]
pub(super) struct Share {
    pub(super) lowest: f64,
    pub(super) highest: f64,
    /// How far around both ends it turns into the recordings that come before and after it.
    pub(super) crossfade: f64,
}

impl Share {
    /// Any velocity at all.
    pub(super) const WHOLE: Self = Self {
        lowest: 0.0,
        highest: 1.0,
        crossfade: 0.0,
    };

    /// Whether it is heard anywhere from one velocity to another.
    pub(super) fn is_heard(self, [softest, hardest]: [f64; 2]) -> bool {
        let further = self.crossfade / 2.0;
        (self.lowest <= 0.0 || hardest >= self.lowest - further)
            && (self.highest >= 1.0 || softest < self.highest + further)
    }

    /// How much of it is heard at a velocity, from 0 to 1. Two recordings that turn into each other
    /// are as loud together as each alone, as long as they have nothing in common. Two strikes of
    /// the same string do, and partly cancel each other out.
    fn at(self, velocity: f64) -> f64 {
        let way = |edge: f64| {
            if self.crossfade > 0.0 {
                ((velocity - edge) / self.crossfade + 0.5).clamp(0.0, 1.0)
            } else if velocity >= edge {
                1.0
            } else {
                0.0
            }
        };
        let risen = if self.lowest > 0.0 {
            way(self.lowest)
        } else {
            1.0
        };
        let left = if self.highest < 1.0 {
            1.0 - way(self.highest)
        } else {
            1.0
        };
        libm::sin(FRAC_PI_2 * risen) * libm::sin(FRAC_PI_2 * left)
    }
}

impl Layer {
    /// `root` is the pitch that is heard in the recording, and `gain` is what it is multiplied by.
    pub(super) fn new(player: Player, root: f64, gain: f64, share: Share) -> Self {
        Self {
            player,
            root: hertz(root),
            gain,
            share,
            shares: Memo::new(),
            follower: Follower::new([0.0, 1.0], TURN),
        }
    }

    /// Adds the next block, played at these pitches in hertz and as hard as this.
    pub(super) fn add_to(
        &mut self,
        block: &mut Block,
        hertz: &[f64; BLOCK],
        velocities: &[f64; BLOCK],
    ) {
        let share = self.share;
        let mut shares = velocities.map(|velocity| self.shares.get(velocity, |at| share.at(at)));
        self.follower.follow(&mut shares);
        for ((frame, hertz), share) in block.iter_mut().zip(hertz).zip(shares) {
            let speed = speed::of(*hertz, self.root);
            if share > 0.0 {
                let played = self.player.next(speed);
                for (sum, sample) in frame.iter_mut().zip(played) {
                    *sum += sample * self.gain * share;
                }
            } else {
                self.player.skip(speed);
            }
        }
    }
}
