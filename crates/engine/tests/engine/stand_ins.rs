//! Simple instruments and effects that make it easy to see what the engine does.

use std::f64::consts::TAU;

use moonliner_engine::{
    BLOCK, Block, Control, Effect, Frame, Instrument, Library, Note, Recording, SAMPLE_RATE,
    Settings, Time, Voice, samples,
};

pub fn library() -> Library {
    let mut library = Library::default();
    library.add_instrument("test/wave", "Plays a sine wave.", |_| Wave);
    library.add_instrument("test/click", "Plays a single frame.", Click::new);
    library.add_instrument("test/hat", "Is stopped by the next note.", |_| Hat);
    library.add_instrument("test/player", "Plays a recording.", Player::new);
    library.add_effect("test/volume", "Multiplies the sound.", Volume::new);
    library.add_effect("test/echo", "Repeats the sound once.", Echo::new);
    library.add_effect(
        "test/look-ahead",
        "Needs to see what comes.",
        LookAhead::new,
    );
    library.add_effect(
        "test/add-sidechain",
        "Adds what it hears.",
        AddSidechain::new,
    );
    library
}

/// Plays each note as a sine wave that starts and stops at once.
pub struct Wave;

impl Instrument for Wave {
    fn play(&self, notes: &[Note], index: usize) -> Box<dyn Voice> {
        Box::new(WaveVoice {
            note: notes[index].clone(),
            turns: 0.0,
        })
    }
}

struct WaveVoice {
    note: Note,
    /// How often the wave has gone up and down.
    turns: f64,
}

impl Voice for WaveVoice {
    fn process(&mut self, start: Time, out: &mut [Frame]) {
        for (frame, hertz) in out.iter_mut().zip(self.note.frequency.values(start)) {
            *frame = [libm::sin(TAU * self.turns) * self.note.velocity; 2];
            self.turns += hertz / f64::from(SAMPLE_RATE);
        }
    }
}

/// Plays each note as a single full frame, or as silence with a full frame at the end.
pub struct Click {
    at_end: bool,
}

impl Click {
    pub fn new(settings: &mut Settings<'_>) -> Self {
        Self {
            at_end: settings.choice(
                "at",
                "Which end of the note clicks.",
                &[("start", false), ("end", true)],
            ),
        }
    }
}

impl Instrument for Click {
    fn end(&self, notes: &[Note], index: usize) -> Time {
        notes[index].end + 1
    }

    fn play(&self, notes: &[Note], index: usize) -> Box<dyn Voice> {
        let Note { start, end, .. } = notes[index];
        Box::new(ClickVoice(if self.at_end { end } else { start }))
    }
}

pub struct ClickVoice(Time);

impl Voice for ClickVoice {
    fn process(&mut self, start: Time, out: &mut [Frame]) {
        for (frame, now) in out.iter_mut().zip(start..) {
            if now == self.0 {
                *frame = [1.0; 2];
            }
        }
    }
}

/// Plays each note at a full level for a quarter of a second. The next note stops it.
struct Hat;

impl Instrument for Hat {
    fn end(&self, notes: &[Note], index: usize) -> Time {
        let end = notes[index].start + samples(0.25);
        notes.get(index + 1).map_or(end, |next| end.min(next.start))
    }

    fn play(&self, _: &[Note], _: usize) -> Box<dyn Voice> {
        Box::new(HatVoice)
    }
}

struct HatVoice;

impl Voice for HatVoice {
    fn process(&mut self, _: Time, out: &mut [Frame]) {
        out.fill([1.0; 2]);
    }
}

/// Plays a recording from its start on every note.
struct Player(Recording);

impl Player {
    fn new(settings: &mut Settings<'_>) -> Self {
        Self(settings.recording("recording", "What to play."))
    }
}

impl Instrument for Player {
    fn play(&self, notes: &[Note], index: usize) -> Box<dyn Voice> {
        Box::new(PlayerVoice {
            recording: self.0.clone(),
            start: notes[index].start,
        })
    }
}

struct PlayerVoice {
    recording: Recording,
    start: Time,
}

impl Voice for PlayerVoice {
    fn process(&mut self, start: Time, out: &mut [Frame]) {
        let from = usize::try_from(start - self.start).expect("the note has started");
        for (frame, recorded) in out.iter_mut().zip(self.recording.iter().skip(from)) {
            *frame = recorded.map(f64::from);
        }
    }
}

/// Multiplies the sound by a number.
pub struct Volume {
    times: Control,
}

impl Volume {
    pub fn new(settings: &mut Settings<'_>) -> Self {
        let evenly = settings.number("times", "What to multiply by.", 1.0, 0.0..=10.0);
        let by_ratio = settings.ratio("timesByRatio", "The same, by ratio.", 1.0, 0.1..=10.0);
        let in_ticks = settings.ticks("timesInTicks", "The same, as a time.", 960.0, 1.0..=9600.0);
        let moves = settings.choice(
            "moves",
            "Which of these to use.",
            &[
                ("evenly", &evenly),
                ("byRatio", &by_ratio),
                ("withTempo", &in_ticks),
            ],
        );
        Self {
            times: moves.clone(),
        }
    }
}

impl Effect for Volume {
    fn process(&mut self, start: Time, audio: &mut Block, _: Option<&Block>) {
        for (frame, times) in audio.iter_mut().zip(self.times.values(start)) {
            for sample in frame {
                *sample *= times;
            }
        }
    }
}

/// Adds one repeat at half the level.
struct Echo {
    held: Vec<Frame>,
    oldest: usize,
}

impl Echo {
    fn new(settings: &mut Settings<'_>) -> Self {
        let length =
            samples(settings.fixed("seconds", "The time to the repeat.", 0.25, 0.01..=100.0));
        Self {
            held: vec![[0.0; 2]; usize::try_from(length).expect("a time is positive")],
            oldest: 0,
        }
    }
}

impl Effect for Echo {
    fn process(&mut self, _: Time, audio: &mut Block, _: Option<&Block>) {
        for frame in audio {
            let repeat = std::mem::replace(&mut self.held[self.oldest], *frame);
            self.oldest = (self.oldest + 1) % self.held.len();
            for (sample, repeat) in frame.iter_mut().zip(repeat) {
                *sample += repeat * 0.5;
            }
        }
    }

    fn tail(&self) -> Time {
        Time::try_from(self.held.len()).expect("the repeat is short")
    }
}

/// Changes nothing, but needs to see 100 samples ahead.
struct LookAhead(Vec<Frame>);

impl LookAhead {
    const SAMPLES: usize = 100;

    fn new(_: &mut Settings<'_>) -> Self {
        Self(vec![[0.0; 2]; Self::SAMPLES])
    }
}

impl Effect for LookAhead {
    fn process(&mut self, _: Time, audio: &mut Block, _: Option<&Block>) {
        self.0.extend(audio.iter());
        for (frame, late) in audio.iter_mut().zip(self.0.drain(..BLOCK)) {
            *frame = late;
        }
    }

    fn latency(&self) -> Time {
        Time::try_from(Self::SAMPLES).expect("it is small")
    }
}

/// Adds the sound that it listens to.
struct AddSidechain;

impl AddSidechain {
    fn new(settings: &mut Settings<'_>) -> Self {
        settings.needs_sidechain();
        Self
    }
}

impl Effect for AddSidechain {
    fn process(&mut self, _: Time, audio: &mut Block, sidechain: Option<&Block>) {
        let sidechain = sidechain.expect("the tests always give it a sidechain");
        for (frame, heard) in audio.iter_mut().zip(sidechain) {
            for (sample, heard) in frame.iter_mut().zip(heard) {
                *sample += heard;
            }
        }
    }
}
