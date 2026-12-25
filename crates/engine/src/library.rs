//! The instruments and effects that scores can use.

use std::{collections::BTreeMap, sync::Arc};

use crate::{
    settings::Settings,
    sound::{Effect, Instrument},
};

/// The frames of an audio file at [`SAMPLE_RATE`](crate::SAMPLE_RATE), each with a sample
/// for the left speaker and one for the right.
pub type Recording = Arc<[[f32; 2]]>;

/// The recordings in a score, by id.
///
/// The engine never opens files, so that it can also run where there are none.
pub type Recordings = BTreeMap<String, Recording>;

type Make<T> = Box<dyn Fn(&mut Settings<'_>) -> Box<T> + Send + Sync>;

/// The instruments and effects that scores can use, by name. A new library is empty.
#[derive(Default)]
pub struct Library {
    pub(crate) instruments: BTreeMap<String, Make<dyn Instrument>>,
    pub(crate) effects: BTreeMap<String, Make<dyn Effect>>,
}

impl Library {
    /// Adds an instrument. `make` reads its settings from a score, once for each track that
    /// uses it.
    ///
    /// Put your own name in front, such as `owner/organ`. An instrument that already has
    /// this name is replaced.
    pub fn add_instrument<T: Instrument + 'static>(
        &mut self,
        name: impl Into<String>,
        make: impl Fn(&mut Settings<'_>) -> T + Send + Sync + 'static,
    ) {
        let make: Make<dyn Instrument> = Box::new(move |settings| Box::new(make(settings)));
        self.instruments.insert(name.into(), make);
    }

    /// Adds an effect, in the same way as an instrument.
    pub fn add_effect<T: Effect + 'static>(
        &mut self,
        name: impl Into<String>,
        make: impl Fn(&mut Settings<'_>) -> T + Send + Sync + 'static,
    ) {
        let make: Make<dyn Effect> = Box::new(move |settings| Box::new(make(settings)));
        self.effects.insert(name.into(), make);
    }
}
