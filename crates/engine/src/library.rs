//! The instruments and effects that scores can use.

use std::{collections::BTreeMap, sync::Arc};

use moonliner_score::{NAME_RULE, Timeline, is_name};

use crate::{
    description::Description,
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

/// The instruments and effects that scores can use, by name. A new library is empty, and a clone
/// shares everything that is in it.
#[derive(Clone, Default)]
pub struct Library {
    pub(crate) instruments: BTreeMap<String, Arc<Entry<dyn Instrument>>>,
    pub(crate) effects: BTreeMap<String, Arc<Entry<dyn Effect>>>,
}

pub(crate) struct Entry<T: ?Sized> {
    about: String,
    pub(crate) make: Make<T>,
}

impl Library {
    /// Adds an instrument. `about` says in a sentence what it is. `make` reads its settings
    /// from a score, once for each track that uses it. It is also called without any settings
    /// to find out which ones there are.
    ///
    /// Put your own name in front, such as `owner/organ`. An instrument that already has
    /// this name is replaced.
    ///
    /// # Panics
    ///
    /// Panics if no score could use the name.
    pub fn add_instrument<T: Instrument + 'static>(
        &mut self,
        name: impl Into<String>,
        about: impl Into<String>,
        make: impl Fn(&mut Settings<'_>) -> T + Send + Sync + 'static,
    ) {
        let make: Make<dyn Instrument> = Box::new(move |settings| Box::new(make(settings)));
        let about = about.into();
        self.instruments
            .insert(checked(name.into()), Arc::new(Entry { about, make }));
    }

    /// Adds an effect, in the same way as an instrument.
    ///
    /// # Panics
    ///
    /// Panics if no score could use the name.
    pub fn add_effect<T: Effect + 'static>(
        &mut self,
        name: impl Into<String>,
        about: impl Into<String>,
        make: impl Fn(&mut Settings<'_>) -> T + Send + Sync + 'static,
    ) {
        let make: Make<dyn Effect> = Box::new(move |settings| Box::new(make(settings)));
        let about = about.into();
        self.effects
            .insert(checked(name.into()), Arc::new(Entry { about, make }));
    }

    /// Describes every instrument, in the order of their names.
    #[must_use]
    pub fn describe_instruments(&self) -> Vec<Description> {
        describe(&self.instruments)
    }

    /// Describes every effect, in the order of their names.
    #[must_use]
    pub fn describe_effects(&self) -> Vec<Description> {
        describe(&self.effects)
    }
}

fn checked(name: String) -> String {
    assert!(is_name(&name), "{name} {NAME_RULE}");
    name
}

fn describe<T: ?Sized>(entries: &BTreeMap<String, Arc<Entry<T>>>) -> Vec<Description> {
    let (nothing, recordings) = (BTreeMap::new(), Recordings::new());
    let timeline = Timeline::default();
    let entries = entries.iter().map(|(name, entry)| {
        let mut settings = Settings::new(&nothing, false, "", &timeline, &recordings);
        (entry.make)(&mut settings);
        settings.describe(name, &entry.about)
    });
    entries.collect()
}
