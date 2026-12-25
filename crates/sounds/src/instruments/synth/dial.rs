//! Dials that other parts of the synth can turn.

use moonliner_engine::{BLOCK, Settings};

use super::routing::{Route, Source, Sources};
use crate::controls::{Dial, Range};

/// A dial, and all that moves it.
#[derive(Clone)]
pub(super) struct RoutedDial {
    dial: Dial,
    routes: Vec<Route>,
}

impl RoutedDial {
    /// Lets some sources move a dial, by settings with `name` at the end. `furthest` is how far
    /// each of them can move it, on the scale that the dial turns on.
    pub(super) fn new(
        settings: &mut Settings<'_>,
        dial: Dial,
        sources: &[Source],
        name: &str,
        furthest: f64,
    ) -> Self {
        Self {
            dial,
            routes: Route::all(settings, sources, name, furthest),
        }
    }

    /// A plain dial that some sources can move, by as much as its highest value.
    pub(super) fn plain(
        settings: &mut Settings<'_>,
        sources: &[Source],
        name: &str,
        about: &str,
        usual: f64,
        range: Range,
    ) -> Self {
        let furthest = *range.end();
        let dial = Dial::new(settings, name, about, usual, range);
        Self::new(settings, dial, sources, name, furthest)
    }

    /// Whether it stays at 0 for the whole song.
    pub(super) fn is_off(&self) -> bool {
        self.routes.is_empty() && self.dial.range() == (0.0..=0.0)
    }

    /// The values in the block that `sources` is at.
    pub(super) fn values(&mut self, sources: &mut Sources<'_>) -> [f64; BLOCK] {
        let Self { dial, routes } = self;
        let start = sources.phrase.start;
        dial.moved_values(start, |places| {
            for route in routes {
                let amounts = route.amount.values(start);
                let moves = sources.values(route.source);
                for ((place, amount), by) in places.iter_mut().zip(amounts).zip(moves) {
                    *place += amount * by;
                }
            }
        })
    }
}
