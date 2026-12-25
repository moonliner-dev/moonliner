//! The engine for JavaScript, as WebAssembly.
//!
//! This only passes things on to the crates that do the work. `packages/engine` turns it into what
//! people use, and its tests cover both.

use std::panic;

use moonliner_engine::Library;
use moonliner_player::read_wav;
use moonliner_score::ValidScore;
use moonliner_sounds::Multisample;
use serde_json::json;
use wasm_bindgen::{prelude::*, throw_str};

/// Lets JavaScript know what went wrong if there is a mistake in the engine. It would only learn
/// that the engine stopped.
#[wasm_bindgen(start)]
fn start() {
    panic::set_hook(Box::new(|panic| throw_str(&panic.to_string())));
}

/// Checks a score by itself, without its sounds.
///
/// # Errors
///
/// Returns everything that is wrong with it.
#[wasm_bindgen(js_name = checkScore)]
pub fn check_score(score: &str) -> Result<(), JsError> {
    ValidScore::from_json(score)?;
    Ok(())
}

/// The audio files that the description of an instrument needs.
///
/// # Errors
///
/// Returns why the description can't be read.
#[wasm_bindgen(js_name = filesOf)]
pub fn files_of(description: &str) -> Result<Vec<String>, JsError> {
    let description: Multisample = serde_json::from_str(description)?;
    Ok(description.files().into_iter().map(str::to_owned).collect())
}

/// Describes everything that comes with Moonliner, as JSON.
#[wasm_bindgen(js_name = describeSounds)]
#[must_use]
pub fn describe_sounds() -> String {
    let library = moonliner_sounds::library();
    let descriptions = json!({
        "instruments": library.describe_instruments(),
        "effects": library.describe_effects(),
    });
    descriptions.to_string()
}

/// A recording at the sample rate of the engine.
#[wasm_bindgen]
pub struct Recording(moonliner_engine::Recording);

#[wasm_bindgen]
impl Recording {
    /// Takes samples for the left and the right speaker in turn.
    #[wasm_bindgen(constructor)]
    #[must_use]
    pub fn new(samples: &[f32]) -> Self {
        Self(samples.as_chunks().0.into())
    }

    /// Reads a WAV file.
    ///
    /// # Errors
    ///
    /// Returns why it can't be played.
    #[wasm_bindgen(js_name = readWav)]
    pub fn read_wav(file: &[u8]) -> Result<Self, JsError> {
        Ok(Self(read_wav(file)?))
    }

    /// How long it is.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn frames(&self) -> usize {
        self.0.len()
    }
}

/// Recordings by name.
#[wasm_bindgen]
#[derive(Default)]
pub struct Recordings(moonliner_engine::Recordings);

#[wasm_bindgen]
impl Recordings {
    /// None at first.
    #[wasm_bindgen(constructor)]
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds one, which both then share.
    pub fn add(&mut self, name: String, recording: &Recording) {
        self.0.insert(name, recording.0.clone());
    }
}

/// An instrument that is made of recordings.
#[wasm_bindgen]
pub struct Instrument {
    description: Multisample,
    recordings: Recordings,
}

#[wasm_bindgen]
impl Instrument {
    /// Takes the description as JSON, and its files by the names that it gives them.
    ///
    /// # Errors
    ///
    /// Returns everything that is wrong or missing.
    #[wasm_bindgen(constructor)]
    pub fn new(description: &str, recordings: Recordings) -> Result<Self, JsError> {
        let description: Multisample = serde_json::from_str(description)?;
        description.add_to(&mut Library::default(), &recordings.0)?;
        Ok(Self {
            description,
            recordings,
        })
    }
}

/// Everything that a score can use.
#[wasm_bindgen]
pub struct Sounds {
    library: Library,
    recordings: Recordings,
}

#[wasm_bindgen]
impl Sounds {
    /// What comes with Moonliner, and the recordings of a score by their ids.
    #[wasm_bindgen(constructor)]
    #[must_use]
    pub fn new(recordings: Recordings) -> Self {
        Self {
            library: moonliner_sounds::library(),
            recordings,
        }
    }

    /// Adds an instrument that is made of recordings.
    ///
    /// # Errors
    ///
    /// Returns everything that is wrong with it.
    pub fn add(&mut self, instrument: &Instrument) -> Result<(), JsError> {
        let Instrument {
            description,
            recordings,
        } = instrument;
        description.add_to(&mut self.library, &recordings.0)?;
        Ok(())
    }
}

/// Plays a song a piece at a time.
#[wasm_bindgen]
pub struct Player(moonliner_player::Player);

#[wasm_bindgen]
impl Player {
    /// Takes the score as JSON.
    ///
    /// # Errors
    ///
    /// Returns everything that is wrong with it, or that doesn't fit the sounds.
    #[wasm_bindgen(constructor)]
    pub fn new(score: &str, sounds: Sounds) -> Result<Self, JsError> {
        let score = ValidScore::from_json(score)?;
        let Sounds {
            library,
            recordings,
        } = sounds;
        let player = moonliner_player::Player::new(score, library, recordings.0)?;
        Ok(Self(player))
    }

    /// Plays the next piece. Returns whether there was one.
    pub fn play(&mut self) -> bool {
        self.0.play()
    }

    /// Plays what is left, and returns the mix.
    pub fn rest(&mut self) -> Vec<f32> {
        self.0.rest().into_flattened()
    }

    /// Goes to a frame.
    pub fn seek(&mut self, frame: usize) {
        self.0.seek(frame);
    }

    /// The mix in the last piece, for the left and the right speaker in turn.
    #[must_use]
    pub fn mix(&self) -> Vec<f32> {
        self.0.mix().as_flattened().to_vec()
    }

    /// The same for a track or a bus.
    #[must_use]
    pub fn source(&self, id: &str) -> Option<Vec<f32>> {
        Some(self.0.source(id)?.as_flattened().to_vec())
    }

    /// Where the last piece ends.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn position(&self) -> usize {
        self.0.position()
    }

    /// Where the last piece of all ends.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn length(&self) -> usize {
        self.0.length()
    }

    /// Where the silence starts in what was played so far.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn heard(&self) -> usize {
        self.0.heard()
    }

    /// When everything in the song happens, as JSON.
    #[must_use]
    pub fn times(&self) -> String {
        json!(self.0.times()).to_string()
    }

    /// The report as JSON, once everything was played.
    #[must_use]
    pub fn report(&self) -> Option<String> {
        Some(json!(self.0.report()?).to_string())
    }

    /// The report as text.
    #[wasm_bindgen(js_name = reportText)]
    #[must_use]
    pub fn report_text(&self) -> Option<String> {
        Some(self.0.report()?.to_string())
    }
}
