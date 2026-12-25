//! What an instrument and an effect have to do.

use crate::{
    audio::{Block, Frame, Time},
    control::Control,
};

/// Turns notes into sound.
pub trait Instrument: Send + Sync {
    /// When the sound of a note is over. This is after the end of the note if it fades out.
    fn end(&self, note: &Note) -> Time {
        note.end
    }

    /// Starts to play a note. This is called when its time has come.
    fn play(&self, note: Note) -> Box<dyn Voice>;
}

/// A note for an instrument to play.
pub struct Note {
    /// When the note starts.
    pub start: Time,
    /// When the note is let go.
    pub end: Time,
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
    /// Writes the next piece of the sound into `out`, which is silent and at most a block
    /// long. `start` is the time of its first frame. The first call is at the start of the
    /// note, each of the others goes on where the one before stopped, and the last stops at
    /// the end of the sound.
    fn process(&mut self, start: Time, out: &mut [Frame]);
}

/// Changes sound that goes through it.
pub trait Effect: Send {
    /// Changes the next block of audio. `start` is the time of its first frame, which can
    /// be before the song. `sidechain` is the sound that the effect listens to, if the
    /// score gives it one.
    fn process(&mut self, start: Time, audio: &mut Block, sidechain: Option<&Block>);

    /// How many samples later the sound comes out than it goes in, for an effect that has to
    /// look ahead. The engine holds everything else back by as much.
    fn latency(&self) -> Time {
        0
    }

    /// How long the effect goes on after the sound that goes in has stopped, such as the
    /// time that a reverb rings.
    fn tail(&self) -> Time {
        0
    }
}
