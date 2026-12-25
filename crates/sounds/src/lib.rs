//! The instruments and effects that come with Moonliner.
//!
//! They use nothing of the [engine](moonliner_engine) that isn't open to everybody, so they
//! also show how to make your own.
//!
//! - `instruments` makes sound from notes: the synthesiser, the sampler and the drums.
//! - `effects` changes sound, with one file for each effect.
//! - `controls` holds the knobs that several of them have, such as envelopes and tied notes.
//! - `dsp` holds the maths that they share, such as filters, delay lines and oversampling.
//!
//! ```
//! use moonliner_engine::{Recordings, Renderer};
//! use moonliner_score::ValidScore;
//!
//! let score = ValidScore::from_json(
//!     r#"{
//!         "version": 1,
//!         "title": "One second of A",
//!         "length": 1920,
//!         "tempo": 120,
//!         "meter": [{ "at": 0, "beats": 4, "unit": 4 }],
//!         "tracks": [{
//!             "id": "lead",
//!             "instrument": { "name": "synth", "settings": { "filter1Type": "lowPass24" } },
//!             "notes": [{ "at": 0, "length": 1920, "pitch": 69, "velocity": 0.8 }]
//!         }]
//!     }"#,
//! )?;
//! let renderer = Renderer::new(&score, &moonliner_sounds::library(), &Recordings::new())?;
//! let audio: Vec<_> = renderer.until_silent().flatten().collect();
//! assert!(audio.len() > 48_000);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

mod controls;
mod dsp;
mod effects;
mod instruments;

use moonliner_engine::Library;

pub use dsp::windowed_sinc;
pub use instruments::{Multisample, MultisampleError};

/// What a [`Multisample`] is made of.
pub mod multisample {
    pub use crate::{
        controls::UsualEnvelope,
        instruments::{Loop, Stops, Trigger, Zone},
    };
}

/// A library with everything that comes with Moonliner. Your own instruments and effects can
/// be added to it.
#[must_use]
pub fn library() -> Library {
    let mut library = Library::default();
    library.add_instrument(
        "synth",
        "Plays basses, leads, pads and all other sounds of electronic music.",
        instruments::Synth::new,
    );
    library.add_instrument(
        "sampler",
        "Plays a recording at any pitch, such as a drum, a voice or a note of a piano.",
        instruments::Sampler::new,
    );
    add_drums(&mut library);
    add_effects(&mut library);
    library
}

fn add_drums(library: &mut Library) {
    library.add_instrument(
        "kick",
        "Plays bass drums and 808 basses. The drum ends on the pitch of the note, which is 31 for \
         a usual kick, and slides with it.",
        instruments::Kick::new,
    );
    library.add_instrument(
        "snare",
        "Plays snare drums. Note 60 plays the drum as it is set, and other notes higher or lower.",
        instruments::Snare::new,
    );
    library.add_instrument(
        "clap",
        "Plays clapping hands, from one hard smack to a small crowd. Note 60 plays them as they \
         are set, and other notes higher or lower.",
        instruments::Clap::new,
    );
    library.add_instrument(
        "rim",
        "Plays a stick on the rim of a drum, and claves and wood blocks as well. Note 60 plays it \
         as it is set, and other notes higher or lower.",
        instruments::Rim::new,
    );
    library.add_instrument(
        "hat",
        "Plays hi-hats. A short note plays a closed one, and a quarter note or longer an open one, \
         which the next note stops. Note 60 plays them as they are set, and other notes higher or \
         lower.",
        instruments::Hat::new,
    );
    library.add_instrument(
        "cymbal",
        "Plays crash and ride cymbals. Note 60 plays them as they are set, and other notes higher \
         or lower.",
        instruments::Cymbal::new,
    );
    library.add_instrument(
        "cowbell",
        "Plays cowbells, which can also play the melodies of phonk. Note 60 plays the bell as it \
         is set, and other notes higher or lower.",
        instruments::Cowbell::new,
    );
    library.add_instrument(
        "tom",
        "Plays toms, congas and other drums that are tuned. The drum plays the pitch of the note, \
         which is 41 for a low tom and 50 for a high one.",
        instruments::Tom::new,
    );
    library.add_instrument(
        "shaker",
        "Plays shakers, maracas and tambourines. Note 60 plays them as they are set, and other \
         notes higher or lower.",
        instruments::Shaker::new,
    );
}

fn add_effects(library: &mut Library) {
    library.add_effect(
        "lowPass",
        "Takes away what is above a cutoff, which makes the sound darker.",
        effects::Filter::low_pass,
    );
    library.add_effect(
        "highPass",
        "Takes away what is below a cutoff, which makes the sound thinner.",
        effects::Filter::high_pass,
    );
    library.add_effect(
        "bandPass",
        "Leaves only what is around a cutoff, as if the sound came out of a small radio.",
        effects::Filter::band_pass,
    );
    library.add_effect(
        "notch",
        "Takes away only what is around a cutoff, such as a hum.",
        effects::Filter::notch,
    );
    library.add_effect(
        "equalizer",
        "Turns five parts of the sound up or down, from the bass to the air.",
        effects::Equalizer::new,
    );
    library.add_effect(
        "compressor",
        "Turns down what is loud, which evens a sound out. With a sidechain it reacts to how loud \
         another track is instead. To make room for a kick, use `duck`.",
        effects::Compressor::new,
    );
    library.add_effect(
        "duck",
        "Turns the sound down by a set amount at each hit of its sidechain and lets it come back, \
         so that a kick has room in a bass. The sidechain can be a whole drum kit: all drums and \
         cymbals count as hits, and only hats and shakers don't. Let it listen to dry drums, \
         because reverb or very heavy distortion adds hits or hides them.",
        effects::Duck::new,
    );
    library.add_effect(
        "limiter",
        "Keeps a sound under a ceiling without cutting off its peaks. It belongs at the end of \
         the master.",
        effects::Limiter::new,
    );
    library.add_effect(
        "delay",
        "Repeats the sound on the beat, a little quieter each time.",
        effects::Delay::new,
    );
    library.add_effect(
        "reverb",
        "Puts the sound into a room, from a small chamber to a cathedral.",
        effects::Reverb::new,
    );
    library.add_effect(
        "distortion",
        "Pushes the sound until it changes its shape, which makes it thicker, brighter and \
         rougher.",
        effects::Distortion::new,
    );
    library.add_effect(
        "bitcrusher",
        "Makes the sound rough and digital, like an early sampler or a game console.",
        effects::Bitcrusher::new,
    );
    library.add_effect(
        "chorus",
        "Adds a second sound that drifts slightly out of tune, as if two people played. It \
         makes a sound wide and warm.",
        effects::Chorus::new,
    );
    library.add_effect(
        "flanger",
        "Sweeps a row of gaps through the sound, like a jet that flies past.",
        effects::Flanger::new,
    );
    library.add_effect(
        "phaser",
        "Sweeps a few gaps through the sound, which makes it swirl. It is softer than a \
         flanger.",
        effects::Phaser::new,
    );
    library.add_effect(
        "width",
        "Makes a sound narrower or wider, and keeps its bass in the middle.",
        effects::Width::new,
    );
}
