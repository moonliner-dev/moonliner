//! What an instrument and an effect have to do.

use crate::{
    audio::{Block, Frame, Time},
    control::Control,
};

/// Turns notes into sound.
///
/// Both functions get all the notes of the track and the place of the one that they are
/// about. Most instruments only look at that one. The others are there for a closed hi-hat
/// that stops an open one, or for a note that slides in from the one before.
pub trait Instrument: Send + Sync {
    /// When the sound of a note is over. This is after the end of the note if it fades out.
    fn end(&self, notes: &[Note], index: usize) -> Time {
        notes[index].end
    }

    /// Starts to play a note. This is called when its time has come.
    fn play(&self, notes: &[Note], index: usize) -> Box<dyn Voice>;
}

/// A note for an instrument to play.
#[derive(Clone, Debug)]
pub struct Note {
    /// When the note starts.
    pub start: Time,
    /// When the note is let go.
    pub end: Time,
    /// The key that is played, as a MIDI note number.
    pub pitch: f64,
    /// How hard the note is played, from 0 to 1.
    pub velocity: f64,
    /// The pitch in hertz, which moves if the note slides.
    pub frequency: Control,
}

/// The sound of one note.
///
/// It can only depend on the notes and the settings of its instrument. It therefore sounds
/// the same whatever other tracks play, and can be worked out on its own.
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
    /// time that a reverb rings. This is on top of the latency. If a knob changes it, it is
    /// the longest that it can be.
    ///
    /// Nothing is heard after it, so count until the sound is far below -90 dB. What comes later
    /// in the mixer can still turn it up. Waiting for too long costs little, because
    /// [`until_silent`](crate::Renderer::until_silent) stops at the silence.
    fn tail(&self) -> Time {
        0
    }
}
