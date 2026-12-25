//! Where the audio ends.

use moonliner_engine::{Frame, Recordings, Renderer};
use serde_json::{Value, json};

use crate::studio::{QUARTER, click, render, renderer, song, sounding, tone};

fn start(song: &Value) -> Renderer {
    renderer(song, &Recordings::new()).expect("the score fits the library")
}

#[test]
fn goes_on_until_the_last_sound_that_can_be_heard() {
    // It clicks at the end of the song. The repeats at -86 dB come one and two seconds later, and
    // the one after three seconds is at -92 dB.
    let echo = |seconds: u32| json!({ "name": "test/echo", "settings": { "seconds": seconds } });
    let quiet = json!({ "name": "test/volume", "settings": { "times": 1e-4 } });
    let song = song(&json!({ "tracks": [{
        "id": "a",
        "instrument": { "name": "test/click", "settings": { "at": "end" } },
        "notes": [{ "at": 0, "length": 3840, "pitch": 69, "velocity": 1 }],
        "channel": { "effects": [quiet, echo(1), echo(2)] },
    }] }));
    let audio: Vec<Frame> = start(&song).until_silent().collect();
    assert_eq!(sounding(&audio), [4 * QUARTER, 6 * QUARTER, 8 * QUARTER]);
    assert!(audio.len() <= 8 * QUARTER + 64);
    assert_eq!(audio, render(&song)[..audio.len()]);
}

#[test]
fn waits_for_an_echo_for_a_minute() {
    let ends = |seconds: f64| {
        let echo = json!({ "name": "test/echo", "settings": { "seconds": seconds } });
        let click = click("a", &json!({ "effects": [echo] }));
        let song = song(&json!({ "tracks": [click] }));
        // The click is half a second into the song, which lasts for two.
        start(&song).until_silent().count() / QUARTER
    };
    assert_eq!(ends(61.0), 2 * 61 + 1);
    assert_eq!(ends(62.0), 4);
}

#[test]
fn leaves_nothing_out_before_the_end_of_the_song() {
    assert_eq!(start(&song(&json!({}))).until_silent().count(), 4 * QUARTER);
}

#[test]
fn fades_out_at_the_end_of_the_song() {
    // An effect that looks ahead makes the renderer start before the song.
    let effects = json!({ "effects": [{ "name": "test/echo" }, { "name": "test/look-ahead" }] });
    // At this tempo, the song has 96,807 samples, which are no whole blocks.
    let song = song(&json!({ "tempo": 119, "tracks": [tone("a", &effects)] }));
    let audio: Vec<Frame> = start(&song).until_end(0.5).collect();
    let whole = render(&song);
    assert_eq!(audio.len(), 96_807);
    let fade = audio.len() - QUARTER;
    assert_eq!(audio[..fade], whole[..fade]);
    let half = fade + QUARTER / 2;
    for (faded, whole) in audio[half].iter().zip(whole[half]) {
        assert!((faded - whole * 0.5).abs() < 1e-4, "{faded} of {whole}");
    }
    assert_eq!(audio[audio.len() - 1], [0.0; 2]);
}
