//! Short ways to write a song and to render it.

use std::f64::consts::TAU;

use moonliner_engine::{Frame, Library, Recordings, Renderer};
use moonliner_score::ValidScore;
use serde_json::{Value, json};

/// Samples in a second.
pub const SECOND: usize = 48_000;

/// Ticks in a second of the songs here, which are at 120 beats per minute unless they say
/// otherwise. A tick then has 25 samples.
pub const TICKS: u32 = 1920;

/// Samples in a quarter note of the songs here.
pub const QUARTER: usize = 24_000;

/// Samples in a song of four quarter notes.
pub const SONG: usize = 4 * QUARTER;

/// Renders a song until everything has rung out. It has four quarter notes at 120 beats per
/// minute, unless these fields say otherwise.
pub fn render_song(library: &Library, fields: &Value, recordings: &Recordings) -> Vec<Frame> {
    frames(library, fields, recordings).collect()
}

/// The same, one frame after the other.
fn frames(
    library: &Library,
    fields: &Value,
    recordings: &Recordings,
) -> impl Iterator<Item = Frame> {
    let files = recordings
        .keys()
        .map(|id| json!({ "id": id, "file": "sound.wav" }));
    let song = json!({
        "version": 1,
        "title": "Test",
        "length": 3840,
        "tempo": 120,
        "meter": [{ "at": 0, "beats": 4, "unit": 4 }],
        "recordings": files.collect::<Vec<_>>(),
    });
    let song = with(&song, fields).to_string();
    let score = ValidScore::from_json(&song).expect("the score is valid");
    match Renderer::new(&score, library, recordings) {
        Ok(renderer) => renderer.flatten(),
        Err(problems) => panic!("{problems}"),
    }
}

/// Renders tracks that play for four quarter notes.
pub fn render(tracks: &Value) -> Vec<Frame> {
    let fields = json!({ "tracks": tracks });
    render_song(&moonliner_sounds::library(), &fields, &Recordings::new())
}

/// Plays notes on an instrument, in a song that is as long as they are.
pub fn play(instrument: &str, settings: &Value, notes: &[Value]) -> Vec<Frame> {
    let library = moonliner_sounds::library();
    let song = solo(instrument, settings, notes);
    render_song(&library, &song, &Recordings::new())
}

/// The same, but only the first frames, for a sound that rings for long.
pub fn play_start(count: usize, instrument: &str, settings: &Value, notes: &[Value]) -> Vec<Frame> {
    let library = moonliner_sounds::library();
    let song = solo(instrument, settings, notes);
    frames(&library, &song, &Recordings::new())
        .take(count)
        .collect()
}

/// The fields of a song in which one instrument plays notes, and which is as long as they are.
pub fn solo(instrument: &str, settings: &Value, notes: &[Value]) -> Value {
    let ends = notes.iter().map(|note| {
        let ticks = |name: &str| note[name].as_u64().expect("the note has a place");
        ticks("at") + ticks("length")
    });
    let instrument = json!({ "name": instrument, "settings": settings });
    let track = json!({ "id": "a", "instrument": instrument, "notes": notes });
    json!({ "length": ends.max(), "tracks": [track] })
}

/// A note at full velocity. Its time and its length are in ticks.
pub fn note(at: u32, length: u32, pitch: f64) -> Value {
    json!({ "at": at, "length": length, "pitch": pitch, "velocity": 1 })
}

/// The pitch of a note that is this many hertz high.
pub fn pitch(hertz: f64) -> f64 {
    69.0 + 12.0 * libm::log2(hertz / 440.0)
}

/// Sends a recording through some effects.
pub fn play_through(effects: &Value, recording: Vec<[f32; 2]>) -> Vec<Frame> {
    play_through_in(&json!({ "length": 3840 }), effects, recording)
}

/// The same in a song with another tempo.
pub fn play_through_at(tempo: &Value, effects: &Value, recording: Vec<[f32; 2]>) -> Vec<Frame> {
    let song = json!({ "length": 3840, "tempo": tempo });
    play_through_in(&song, effects, recording)
}

/// The same in a song that has a length.
pub fn play_through_in(song: &Value, effects: &Value, recording: Vec<[f32; 2]>) -> Vec<Frame> {
    let recordings = Recordings::from([("input".to_owned(), recording.into())]);
    let clip = json!({ "at": 0, "length": song["length"], "recording": "input" });
    let track = json!({ "id": "a", "clips": [clip], "channel": { "effects": effects } });
    let song = with(song, &json!({ "audioTracks": [track] }));
    render_song(&moonliner_sounds::library(), &song, &recordings)
}

/// A track with five kicks, each an eighth note after the one before, for a sidechain to hear. In
/// the mix it is 96 dB quieter.
pub fn silent_kick() -> Value {
    let notes: Vec<_> = (0..5).map(|i| note(480 * i, 240, 31.0)).collect();
    json!({
        "id": "kick", "instrument": { "name": "kick" }, "notes": notes,
        "channel": { "gainDb": -96 },
    })
}

/// A recording of a sine wave at full level, which lasts as long as the song.
pub fn sine(hertz: f64) -> Vec<[f32; 2]> {
    sine_at(hertz, 1.0)
}

/// The same at another level.
pub fn sine_at(hertz: f64, level: f64) -> Vec<[f32; 2]> {
    let turns = (0_u32..).map(|now| f64::from(now) * hertz / 48_000.0);
    #[expect(clippy::cast_possible_truncation, reason = "recordings are 32-bit")]
    let samples = turns.map(|turns| [(level * libm::sin(TAU * turns)) as f32; 2]);
    samples.take(SONG).collect()
}

/// Noise at full level, from a linear congruential generator.
pub fn noise() -> impl Iterator<Item = [f32; 2]> {
    let mut random = 1_u32;
    std::iter::repeat_with(move || {
        random = random.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        if random >> 31 == 0 {
            [1.0; 2]
        } else {
            [-1.0; 2]
        }
    })
}

/// A recording that stays at each of these levels, in decibels, for this many samples. Every
/// sample has the level, and is on the other side of 0 from the one before.
pub fn levels(parts: &[(usize, f64)]) -> Vec<[f32; 2]> {
    let mut recording = Vec::new();
    for &(length, db) in parts {
        #[expect(clippy::cast_possible_truncation, reason = "recordings are 32-bit")]
        let level = libm::pow(10.0, db / 20.0) as f32;
        recording.resize(recording.len() + length, [level; 2]);
    }
    for frame in recording.iter_mut().skip(1).step_by(2) {
        *frame = frame.map(|sample| -sample);
    }
    recording
}

/// A recording that is silent until a click on the last sample of the song.
pub fn late_click() -> Vec<[f32; 2]> {
    let mut click = vec![[0.0; 2]; SONG - 1];
    click.push([1.0; 2]);
    click
}

/// A knob that jumps from one value to another at this tick.
pub fn jump(from: f64, at: u32, to: f64) -> Value {
    json!({ "keys": [{ "at": 0, "value": from, "ease": "hold" }, { "at": at, "value": to }] })
}

/// A knob that goes from one value to another in this many ticks.
pub fn slide(from: f64, ticks: u32, to: f64) -> Value {
    json!({ "keys": [{ "at": 0, "value": from }, { "at": ticks, "value": to }] })
}

/// These settings with some others added or changed.
pub fn with(settings: &Value, others: &Value) -> Value {
    let mut all = settings.clone();
    for (name, value) in others.as_object().expect("the settings are an object") {
        all[name] = value.clone();
    }
    all
}

/// These settings with another value for one of them.
pub fn set(settings: &Value, name: &str, value: impl Into<Value>) -> Value {
    with(settings, &json!({ name: value.into() }))
}
