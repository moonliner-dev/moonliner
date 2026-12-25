//! Playing a song in pieces. The one here has a bit of everything that a render goes through.

use moonliner_engine::{BLOCK, Library, Recording, Recordings, Renderer};
use moonliner_player::{Player, read_wav};
use moonliner_report::Ears;
use moonliner_score::ValidScore;
use moonliner_sounds::Multisample;
use serde_json::json;

fn score() -> ValidScore {
    ValidScore::from_json(include_str!("../fixtures/song.json")).expect("the score is valid")
}

fn bell() -> Recording {
    let file = include_bytes!("../fixtures/packs/owner/bell/c5.wav");
    read_wav(file).expect("the file can be played")
}

fn library() -> Library {
    let bells = include_str!("../fixtures/packs/owner/bell/instrument.json");
    let bells: Multisample = serde_json::from_str(bells).expect("the description is valid");
    let mut library = moonliner_sounds::library();
    let recordings = Recordings::from([("c5.wav".to_owned(), bell())]);
    let added = bells.add_to(&mut library, &recordings);
    added.expect("the instrument is complete");
    library
}

fn recordings() -> Recordings {
    Recordings::from([("bell".to_owned(), bell())])
}

fn player() -> Player {
    Player::new(score(), library(), recordings()).expect("the score fits")
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "a piece has 32-bit samples"
)]
fn rounded(audio: impl Iterator<Item = [f64; 2]>) -> Vec<[f32; 2]> {
    let frames = audio.map(|frame| frame.map(|sample| sample as f32));
    frames.collect()
}

/// The first frame that isn't the same.
fn difference(one: &[[f32; 2]], other: &[[f32; 2]]) -> Option<usize> {
    let ends = (one.len() != other.len()).then(|| one.len().min(other.len()));
    let differs = one.iter().zip(other).position(|(one, other)| one != other);
    differs.or(ends)
}

#[test]
fn the_pieces_are_the_audio_of_the_engine() {
    let renderer = || Renderer::new(&score(), &library(), &recordings()).unwrap();
    let mut player = player();
    assert_eq!(player.length(), renderer().flatten().count());
    let audio = player.rest();
    assert_eq!(
        difference(&audio, &rounded(renderer().until_silent())),
        None
    );
    assert_eq!(player.position(), player.length());
}

#[test]
fn every_track_and_bus_is_there_in_time_with_the_mix() {
    let mut renderer = Renderer::new(&score(), &library(), &recordings()).unwrap();
    let mut player = player();
    while player.play() {
        for (i, mix) in player.mix().chunks(BLOCK).enumerate() {
            assert_eq!(mix, rounded(renderer.next().unwrap().into_iter()));
            for id in ["pad", "found", "hall"] {
                let source = player.source(id).unwrap().chunks(BLOCK).nth(i).unwrap();
                assert_eq!(
                    source,
                    rounded(renderer.source(id).unwrap().iter().copied())
                );
            }
        }
    }
    assert!(player.source("nobody").is_none());
}

#[test]
fn a_song_sounds_the_same_from_any_place() {
    let whole = player().rest();
    let mut player = player();
    for frame in [100_000, 30_000] {
        player.seek(frame);
        let start = player.position();
        assert!((0..4096).contains(&(frame - start)), "{frame}: {start}");
        assert_eq!(difference(&player.rest(), &whole[start..]), None);
    }
    player.seek(usize::MAX);
    assert!(!player.play());
}

#[test]
fn a_minute_of_silence_ends_a_song_early() {
    // The delay is turned down to nothing, but could repeat the sound for minutes.
    let score = json!({
        "version": 1, "title": "Test", "length": 960, "tempo": 120,
        "meter": [{ "at": 0, "beats": 4, "unit": 4 }],
        "tracks": [{
            "id": "hat",
            "instrument": { "name": "hat" },
            "notes": [{ "at": 0, "length": 240, "pitch": 60, "velocity": 1 }],
            "channel": { "effects": [{ "name": "delay", "settings": {
                "feedback": 0.95, "mix": { "keys": [
                    { "at": 0, "value": 1, "ease": "hold" }, { "at": 960, "value": 0 },
                ] },
            } }] },
        }],
    });
    let score = ValidScore::from_json(&score.to_string()).unwrap();
    let library = moonliner_sounds::library();
    let mut player = Player::new(score, library, Recordings::new()).unwrap();
    assert!(player.length() > 70 * 48_000);
    let heard = player.rest().len();
    assert_eq!((player.position() - heard) / 48_000, 60);
    assert_eq!(player.length(), player.position());
    assert!(player.report().is_some());
}

#[test]
fn the_report_is_there_once_everything_was_played() {
    let score = score();
    let mut renderer = Renderer::new(&score, &library(), &recordings()).unwrap();
    let mut ears = Ears::new(&score, &library(), &recordings()).unwrap();
    while let Some(block) = renderer.next() {
        ears.hear(&renderer, &block);
    }

    let mut player = player();
    player.play();
    assert!(player.report().is_none());
    // What is skipped is heard all the same.
    player.seek(50_000);
    player.rest();
    assert_eq!(player.report(), Some(&ears.report()));
}

/// Continuous integration runs this on Linux, macOS and Windows. The number may only change
/// together with a change to the sound that is intended and that another test covers.
#[test]
fn gives_the_same_audio_on_every_computer() {
    let mut player = player();
    // FNV-1a, as in the tests of the engine.
    let mut checksum = 0xcbf2_9ce4_8422_2325_u64;
    while player.play() {
        let samples = player.mix().iter().flatten();
        for byte in samples.flat_map(|sample| sample.to_le_bytes()) {
            checksum = (checksum ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3);
        }
    }
    let expected = include_str!("../fixtures/checksum.txt");
    assert_eq!(format!("{checksum:016x}"), expected.trim());
}
