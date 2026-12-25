//! Listening to a song while it is rendered.

use std::{mem, ops::Range};

use moonliner_engine::{BLOCK, Block, Renderer, SILENCE};
use moonliner_meters::{BANDS, Ear, Energy, Excitation};
use moonliner_score::ValidScore;

use crate::{
    mixer::{Input, Mixer},
    report::{Kind, Report},
    summary::{self, seconds},
};

/// Where melodies and chords are heard on any speaker, in hertz.
const MIDS: Range<f64> = 300.0..3000.0;

/// Listens to every track and bus of a song while it is rendered, and then writes a [`Report`].
///
/// It keeps the mix, which takes 23 MB for a minute, and only a few numbers about everything else.
pub struct Ears<'a> {
    score: &'a ValidScore,
    ear: Ear,
    inputs: Vec<Input>,
    /// The finished mix.
    mix: Input,
    filters: Energy,
    /// The piece that isn't finished yet.
    piece: Piece,
    /// Frames since the last step of the ear.
    at: usize,
    heard: Heard,
}

/// All that is remembered of a song.
pub(crate) struct Heard {
    pub(crate) mixer: Mixer,
    pub(crate) mix: Vec<[f32; 2]>,
    /// One after the other, from the start of the song.
    pub(crate) pieces: Vec<Piece>,
    /// The first is at the start of the song, and each of the others a step of the ear later.
    pub(crate) moments: Vec<Moment>,
    /// The energy of each strip in the whole song, and what is left of it in mono.
    pub(crate) in_mono: Vec<[f64; 2]>,
}

/// A few milliseconds of sound.
#[derive(Default)]
pub(crate) struct Piece {
    /// The highest sample that goes into the master, and the highest that comes out.
    pub(crate) peak_before: f64,
    pub(crate) peak: f64,
    /// How much there is to hear in the finished mix, and its energy as it is.
    pub(crate) loudness: f64,
    pub(crate) mix: f64,
    /// The energy of each strip where it arrives at the master, and of all of them together.
    pub(crate) arrivals: Vec<f64>,
    pub(crate) sum: f64,
}

/// What the ear hears in one window.
pub(crate) struct Moment {
    /// The power of all that goes into the master.
    pub(crate) power: f64,
    /// The power of the finished mix, of its sub and bass, and of its mids that come from tracks
    /// other than drums.
    pub(crate) mix: f64,
    pub(crate) low_end: f64,
    pub(crate) music_mids: f64,
    /// For each strip that isn't silent.
    pub(crate) sounds: Vec<Option<Sound>>,
}

/// One strip in a moment.
pub(crate) struct Sound {
    pub(crate) power: f64,
    /// How far it stands out from the others, in decibels.
    pub(crate) clearance: f64,
    /// The strip that hides it most, if it is buried.
    pub(crate) hidden_by: Option<usize>,
}

impl Sound {
    /// Whether there is little left of it to notice.
    pub(crate) fn is_buried(&self) -> bool {
        self.clearance < -10.0
    }
}

impl Piece {
    pub(crate) const FRAMES: usize = 8 * BLOCK;
}

impl<'a> Ears<'a> {
    /// Gets ready to listen to a score.
    #[must_use]
    pub fn new(score: &'a ValidScore) -> Self {
        let mixer = Mixer::new(score);
        Self {
            score,
            ear: Ear::new(),
            inputs: mixer.strips().iter().map(|_| Input::new()).collect(),
            mix: Input::new(),
            filters: Energy::default(),
            piece: Piece::default(),
            at: 0,
            heard: Heard {
                in_mono: vec![[0.0; 2]; mixer.strips().len()],
                mixer,
                mix: Vec::new(),
                pieces: Vec::new(),
                moments: Vec::new(),
            },
        }
    }

    /// Listens to the block that was rendered last, which is `mix`. Call this once for each block,
    /// from the first one on.
    ///
    /// # Panics
    ///
    /// Panics if the renderer plays another score.
    pub fn hear(&mut self, renderer: &Renderer, mix: &Block) {
        let source = |id: &str| {
            let block = renderer.source(id);
            block.expect("the renderer plays the same score")
        };
        let single = single(mix);
        self.heard.mix.extend(single);
        self.piece.loudness += self.filters.next(&single);
        let before = self.heard.mixer.before_master(source);
        self.piece.peak_before = self.piece.peak_before.max(peak(&before));
        self.piece.peak = self.piece.peak.max(peak(mix));
        self.mix.add(mix, self.at);
        for (strip, input) in self.heard.mixer.strips().iter().zip(&mut self.inputs) {
            input.add(source(&strip.id), self.at);
        }
        self.go_on();
    }

    /// Writes the report, once the song is over.
    #[must_use]
    pub fn report(mut self) -> Report {
        // The last window has its middle at the end of the audio.
        for _ in 0..(Ear::WINDOW / 2 + Ear::STEP) / BLOCK {
            for input in self.inputs.iter_mut().chain([&mut self.mix]) {
                input.add(&SILENCE, self.at);
            }
            self.go_on();
        }
        // The first one has its middle before the song.
        self.heard.moments.remove(0);
        summary::write(self.score, &self.heard)
    }

    fn go_on(&mut self) {
        self.at += BLOCK;
        if self.at.is_multiple_of(Piece::FRAMES) {
            self.finish_piece();
        }
        if self.at == Ear::STEP {
            self.at = 0;
            let ear = &self.ear;
            let sounds = self.inputs.iter_mut().map(|input| input.hear(ear));
            let sounds: Vec<_> = sounds.collect();
            let mix = self.mix.hear(ear);
            let moment = self.moment(&sounds, &mix);
            self.heard.moments.push(moment);
        }
    }

    fn finish_piece(&mut self) {
        let mut piece = mem::take(&mut self.piece);
        let energies: Vec<_> = self.inputs.iter_mut().map(Input::energies).collect();
        for (sums, energies) in self.heard.in_mono.iter_mut().zip(&energies) {
            for (sum, energy) in sums.iter_mut().zip(energies) {
                *sum += energy;
            }
        }
        let energies: Vec<_> = energies.iter().map(|&[energy, _]| [energy]).collect();
        let mixer = &self.heard.mixer;
        let arrivals = mixer.arrivals(&energies, seconds(self.heard.pieces.len() * Piece::FRAMES));
        piece.arrivals = arrivals.into_iter().map(|[energy]| energy).collect();
        [piece.sum] = mixer.sum(&energies);
        [piece.mix, _] = self.mix.energies();
        self.heard.pieces.push(piece);
    }

    fn moment(&self, sounds: &[Excitation], mix: &Excitation) -> Moment {
        let (ear, mixer) = (&self.ear, &self.heard.mixer);
        let everything = 0.0..f64::INFINITY;
        let [_, bass, ..] = &BANDS;
        let sum = mixer.sum(sounds);
        // The middle of the window. The first is before the song, where knobs stay as at its start.
        let middle = seconds(self.heard.moments.len() * Ear::STEP) - seconds(Ear::STEP);
        let arrivals = mixer.arrivals(sounds, middle);
        let strips = || mixer.strips().iter().zip(&arrivals);
        // The master changes the mix, but not which part of it is music in each place.
        let mut music = *mix;
        for (place, music) in music.iter_mut().enumerate() {
            let tracks = strips().filter(|(strip, _)| strip.kind == Kind::Music);
            let share = tracks.map(|(_, sound)| sound[place]).sum::<f64>() / sum[place];
            *music *= if share.is_finite() { share } else { 0.0 };
        }
        let sounds = strips().enumerate().map(|(i, (_, sound))| {
            let others = mixer.others(i, &arrivals, &sum);
            let mut heard = Sound {
                power: ear.power(sound, everything.clone()),
                clearance: ear.clearance(sound, &others)?,
                hidden_by: None,
            };
            if heard.is_buried() {
                heard.hidden_by = self.hider(i, &arrivals, &others);
            }
            Some(heard)
        });
        Moment {
            sounds: sounds.collect(),
            power: ear.power(&sum, everything.clone()),
            mix: ear.power(mix, everything.clone()),
            music_mids: ear.power(&music, MIDS),
            low_end: ear.power(mix, 0.0..bass.hertz.end),
        }
    }

    /// The strip that has most of what plays in the places where a sound is.
    fn hider(&self, strip: usize, arrivals: &[Excitation], others: &Excitation) -> Option<usize> {
        // Each place counts by the root of the power, as it does for the clearance.
        let places = arrivals[strip].iter().zip(others);
        let weights = places.map(|(sound, others)| {
            if *others > 0.0 {
                sound.sqrt() / others
            } else {
                0.0
            }
        });
        let weights: Vec<f64> = weights.collect();
        let shares = self.heard.mixer.rivals(strip).map(|rival| {
            let places = arrivals[rival].iter().zip(&weights);
            (
                rival,
                places.map(|(power, weight)| power * weight).sum::<f64>(),
            )
        });
        let most = shares.max_by(|(_, one), (_, other)| one.total_cmp(other));
        most.map(|(rival, _)| rival)
    }
}

fn peak(block: &Block) -> f64 {
    let samples = block.iter().flatten();
    samples.fold(0.0, |peak, sample| sample.abs().max(peak))
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "the meters read 32-bit samples"
)]
fn single(block: &Block) -> [[f32; 2]; BLOCK] {
    block.map(|frame| frame.map(|sample| sample as f32))
}
