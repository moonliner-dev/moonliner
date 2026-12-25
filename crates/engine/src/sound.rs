//! What an instrument and an effect have to do.

use crate::{
    audio::{Block, Frame, Sample},
    control::Control,
};

/// Turns notes into sound.
pub trait Instrument: Send {
    /// Gets ready to play a note.
    fn play(&self, note: Note) -> Box<dyn Voice>;
}

/// A note for an instrument to play.
pub struct Note {
    /// When the note starts.
    pub start: Sample,
    /// When the note is let go.
    pub end: Sample,
    /// How hard the note is played, from 0 to 1.
    pub velocity: f64,
    /// The pitch in hertz, which moves if the note slides.
    pub frequency: Control,
}

/// The sound of one note.
///
/// It can only depend on the note and on the settings of the instrument. A note therefore
/// sounds the same whatever else is played, and can be worked out on its own.
pub trait Voice: Send {
    /// When the sound is over. This is after the end of the note if it fades out.
    fn end(&self) -> Sample;

    /// Writes the next piece of the sound into `out`, which is silent and at most a block
    /// long. `start` is the time of its first frame. The first call is at the start of the
    /// note, and each of the others goes on where the one before stopped.
    fn process(&mut self, start: Sample, out: &mut [Frame]);
}

/// Changes sound that goes through it.
pub trait Effect: Send {
    /// Changes the next block of audio. `start` is the time of its first frame, which can
    /// be before the song. `sidechain` is the sound that the effect listens to, if the
    /// score gives it one.
    fn process(&mut self, start: Sample, audio: &mut Block, sidechain: Option<&Block>);

    /// How many samples later the sound comes out than it goes in, for an effect that has to
    /// look ahead. The engine holds everything else back by as much.
    fn latency(&self) -> Sample {
        0
    }

    /// How long the effect goes on after the sound that goes in has stopped, such as the
    /// time that a reverb rings.
    fn tail(&self) -> Sample {
        0
    }
}
