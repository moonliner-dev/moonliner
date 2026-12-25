//! A song that can be played from any place.

use moonliner_engine::{Library, Recordings};
use moonliner_report::Report;
use moonliner_score::{Problems, ValidScore};

use crate::{
    performance::{PIECE, Performance},
    times::Times,
};

/// Plays a song a piece at a time, and listens to it.
///
/// After each piece, the sound of the mix and of every track and bus is there. The song goes on
/// after its end for as long as any sound could last, or until a minute of silence, and
/// [`heard`](Self::heard) says where the silence starts.
///
/// ```
/// use moonliner_engine::Recordings;
/// use moonliner_player::Player;
/// use moonliner_score::ValidScore;
///
/// let score = ValidScore::from_json(
///     r#"{
///         "version": 1,
///         "title": "One second of A",
///         "length": 1920,
///         "tempo": 120,
///         "meter": [{ "at": 0, "beats": 4, "unit": 4 }],
///         "tracks": [{
///             "id": "lead",
///             "instrument": { "name": "synth" },
///             "notes": [{ "at": 0, "length": 1920, "pitch": 69, "velocity": 0.8 }]
///         }]
///     }"#,
/// )?;
/// let mut player = Player::new(score, moonliner_sounds::library(), Recordings::new())?;
/// while player.play() {
///     let left = player.mix().iter().map(|frame| frame[0]);
///     assert!(left.fold(0.0, f32::max) < 1.0);
/// }
///
/// assert!(player.heard() > 48_000);
/// println!("{}", player.report().expect("everything was played"));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub struct Player {
    score: ValidScore,
    library: Library,
    recordings: Recordings,
    performance: Performance,
}

impl Player {
    /// Gets ready to play a score.
    ///
    /// # Errors
    ///
    /// Returns everything in the score that doesn't fit the instruments, the effects and the
    /// recordings.
    pub fn new(
        score: ValidScore,
        library: Library,
        recordings: Recordings,
    ) -> Result<Self, Problems> {
        let performance = Performance::new(&score, &library, &recordings)?;
        Ok(Self {
            score,
            library,
            recordings,
            performance,
        })
    }

    /// Plays the next piece, which lasts 85 ms, or less at the end. Returns whether there was one.
    pub fn play(&mut self) -> bool {
        self.performance.play()
    }

    /// Plays everything that is left, and returns the mix of it up to where the silence starts.
    pub fn rest(&mut self) -> Vec<[f32; 2]> {
        let start = self.position();
        let mut audio = Vec::new();
        while self.play() {
            audio.extend_from_slice(self.mix());
        }
        audio.truncate(self.heard().saturating_sub(start));
        audio
    }

    /// Goes to a frame. The piece that has it is the next one to play.
    ///
    /// A sound depends on what came before it, so everything up to there is worked out, and going
    /// back starts again from the beginning. Whoever plays a song live should rather keep what was
    /// played.
    #[expect(
        clippy::missing_panics_doc,
        reason = "it can't happen, because the score has been played before"
    )]
    pub fn seek(&mut self, frame: usize) {
        if frame < self.position() {
            self.performance = Performance::new(&self.score, &self.library, &self.recordings)
                .expect("the score still fits");
        }
        while self.position() + PIECE <= frame && self.play() {}
    }

    /// The mix in the last piece. Whatever is louder than full level is above 1 or below -1.
    #[must_use]
    pub fn mix(&self) -> &[[f32; 2]] {
        &self.performance.mix
    }

    /// The sound of a track or a bus in the last piece, after its volume and pan.
    #[must_use]
    pub fn source(&self, id: &str) -> Option<&[[f32; 2]]> {
        self.performance.sources.get(id).map(Vec::as_slice)
    }

    /// Where the last piece ends, in frames from the start of the song.
    #[must_use]
    pub fn position(&self) -> usize {
        self.performance.position
    }

    /// Where the last piece of all ends at the latest. It gets less if a minute of silence ends the
    /// song before.
    #[must_use]
    pub fn length(&self) -> usize {
        self.performance.position + self.performance.left()
    }

    /// Where the silence starts in what was played so far. This is never before the end of the
    /// song, unless the last piece is.
    #[must_use]
    pub fn heard(&self) -> usize {
        self.performance.heard
    }

    /// What the song sounds like, once everything was played.
    #[must_use]
    pub fn report(&self) -> Option<&Report> {
        self.performance.report.as_ref()
    }

    /// When everything in the song happens.
    #[must_use]
    pub fn times(&self) -> Times {
        Times::new(&self.score)
    }
}
