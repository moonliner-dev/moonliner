//! Letting a drum ring.

use moonliner_engine::{Block, Control, Frame, Instrument, Note, Settings, Time, Voice, samples};

use super::hit::{Hit, variation};
use crate::{
    controls::{Dial, Phrase, Phrasing, Silent, seed},
    dsp::{Blocks, Decimator, Drive, Memo, OnePole, TIMES, gain, pressed},
};

/// Seconds in which a drum fades out at its end, so that it doesn't click.
const FADE: f64 = 0.008;

/// How loud a drum is at most, or a little more. This leaves room for two of its parts to reach
/// their peaks together.
const FULL: f64 = 0.85;

/// A kind of drum, with its knobs.
pub(crate) trait DrumKind: Send + Sync + Sized {
    /// A number that no other drum has. Two drums that are hit at once then don't get the same
    /// noise.
    const NUMBER: u64;

    /// How loud the drum is in decibels, so that all of them fit together as a kit.
    const LEVEL_DB: f64;

    /// Where a soft hit starts to sound duller than a hard one, in hertz, and how much duller it
    /// gets. At 1 the highs get quieter by twice as many decibels as the rest, and at 0 by as many.
    const EDGE: f64;
    const DULLNESS: f64;

    /// How hard the drum is usually driven in decibels, and what more of it does.
    const DRIVE: f64;
    const ABOUT_DRIVE: &str;

    /// The average level of the drum before it is driven, where 1 is its peak. A drive makes what
    /// is quiet louder, and the drum is turned down by as much as it does that at this level.
    const AVERAGE: f64;

    /// How different two hits usually are.
    const VARIATION: f64;

    fn new(settings: &mut Settings<'_>) -> Self;

    /// How many seconds the drum rings if nothing stops it.
    fn seconds(&self, note: &Note) -> f64;

    /// What notes do to each other, if there are knobs for that.
    fn phrasing(&self) -> Option<&Phrasing> {
        None
    }

    /// When something else stops the drum, if anything does.
    fn stop(&self, _phrase: &Phrase, _notes: &[Note], _index: usize) -> Option<Time> {
        None
    }

    /// Hits the drum.
    fn strike(&self, hit: Hit) -> impl DrumSound + 'static;
}

/// The sound of a drum, before anybody knows how hard it was hit.
pub(crate) trait DrumSound: Send {
    /// Writes the next block into `out`, in which there are [`TIMES`](crate::dsp::TIMES) frames for
    /// each one that is heard.
    fn write(&mut self, start: Time, out: &mut [Frame]);

    /// Changes the same block again after it was driven, if there is anything to change.
    fn finish(&mut self, _start: Time, _out: &mut [Frame]) {}
}

/// An instrument that plays a drum.
pub(crate) struct Drum<K> {
    kind: K,
    drive_db: Dial,
    variation: Control,
    seed: u64,
}

impl<K: DrumKind> Drum<K> {
    pub(crate) fn new(settings: &mut Settings<'_>) -> Self {
        let about_drive = K::ABOUT_DRIVE;
        Self {
            kind: K::new(settings),
            drive_db: Dial::new(settings, "driveDb", about_drive, K::DRIVE, 0.0..=48.0),
            variation: variation(settings, K::VARIATION),
            seed: seed(settings) ^ K::NUMBER,
        }
    }

    /// The notes that a hit plays. There are none if it goes on with the one before.
    fn phrase(&self, notes: &[Note], index: usize) -> Option<Phrase> {
        match self.kind.phrasing() {
            Some(phrasing) => phrasing.phrase(notes, index),
            None => Some(Phrase::alone(&notes[index])),
        }
    }
}

impl<K: DrumKind> Instrument for Drum<K> {
    fn end(&self, notes: &[Note], index: usize) -> Time {
        let note = &notes[index];
        self.phrase(notes, index).map_or(note.start, |phrase| {
            let over = note.start + samples(self.kind.seconds(note) + FADE);
            let stop = self.kind.stop(&phrase, notes, index);
            stop.map_or(over, |stop| stop.min(over))
        })
    }

    fn play(&self, notes: &[Note], index: usize) -> Box<dyn Voice> {
        let Some(phrase) = self.phrase(notes, index) else {
            return Box::new(Silent);
        };
        let seconds = self.kind.seconds(&notes[index]);
        let hit = Hit::new(phrase, seconds, &self.variation, self.seed);
        Box::new(DrumVoice {
            blocks: Blocks::new(hit.start),
            amplifier: Amplifier {
                level: hit.level * gain(K::LEVEL_DB) * FULL,
                highs: libm::pow(hit.level, K::DULLNESS),
                sound: self.kind.strike(hit),
                drive_db: self.drive_db.clone(),
                drive: Drive::new(),
                evenness: Memo::new(),
                usual: evenness(gain(K::DRIVE) - 1.0, K::AVERAGE),
                average: K::AVERAGE,
                edge: K::EDGE,
                below_edge: OnePole::new(),
                decimator: Decimator::new(),
            },
            end: self.end(notes, index),
        })
    }
}

/// How much quieter a sound with an average level has to be after a drive, so that it is as loud as
/// before.
fn evenness(strength: f64, average: f64) -> f64 {
    average * pressed(1.0, strength) / pressed(average, strength)
}

/// A drum that is ringing.
struct DrumVoice<S> {
    blocks: Blocks,
    amplifier: Amplifier<S>,
    end: Time,
}

/// The sound of a drum, as loud as it was hit.
struct Amplifier<S> {
    sound: S,
    drive_db: Dial,
    drive: Drive,
    evenness: Memo<f64, f64>,
    /// How even the usual drive would make the drum.
    usual: f64,
    average: f64,
    level: f64,
    /// How much quieter the highs are than the rest.
    highs: f64,
    edge: f64,
    below_edge: OnePole<2>,
    decimator: Decimator,
}

impl<S: DrumSound> Amplifier<S> {
    /// The block that starts at a time.
    fn block(&mut self, start: Time) -> Block {
        let block = self.decimator.process(start, |start, out| {
            self.sound.write(start, out);
            let drives = self.drive_db.values(start);
            for (frames, db) in out.chunks_exact_mut(TIMES.into()).zip(drives) {
                let strength = self.drive.strength(db);
                let even = |strength| evenness(strength, self.average);
                let quieter = self.evenness.get(strength, even) / self.usual;
                for frame in frames {
                    let pressed = self.drive.press(*frame, strength);
                    *frame = pressed.map(|sample| sample * quieter);
                }
            }
            self.sound.finish(start, out);
        });
        block.map(|frame| {
            // A soft stick leaves out the highs. In recordings of toms that are hit hard and
            // softly, they get quieter by about twice as many decibels as the rest.
            let below = self.below_edge.below(frame, self.edge);
            [0, 1].map(|side| {
                let above = frame[side] - below[side];
                (below[side] + above * self.highs) * self.level
            })
        })
    }
}

impl<S: DrumSound> Voice for DrumVoice<S> {
    fn process(&mut self, start: Time, out: &mut [Frame]) {
        self.blocks.fill(out, |start| self.amplifier.block(start));
        let fade = f64::from(samples(FADE));
        for (frame, now) in out.iter_mut().zip(start..) {
            let left = (f64::from(self.end - now) / fade).min(1.0);
            *frame = frame.map(|sample| sample * left);
        }
    }
}
