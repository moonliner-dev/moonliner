//! The same score has to give the same audio everywhere.

use moonliner_engine::{Frame, Recordings};
use serde_json::{Value, json};

use crate::{
    drums::DRUMS,
    studio::{
        SECOND, jump, note, play, play_start, play_through, play_through_in, render_song, set,
        silent_kick, slide, solo, with,
    },
};

/// FNV-1a, a checksum that is short enough to write here.
struct Checksum(u64);

impl Checksum {
    fn add(&mut self, audio: &[Frame]) {
        for byte in audio
            .iter()
            .flatten()
            .flat_map(|sample| sample.to_bits().to_le_bytes())
        {
            self.0 = (self.0 ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3);
        }
    }
}

/// Continuous integration runs this on Linux, macOS and Windows, and on both Intel and
/// ARM processors. The number may only change together with a change to the sound that is
/// intended and that another test covers.
#[test]
fn gives_the_same_audio_on_every_computer() {
    let mut checksum = Checksum(0xcbf2_9ce4_8422_2325);
    add_effects(&mut checksum);
    add_synth(&mut checksum);
    add_sampler(&mut checksum);
    add_drums(&mut checksum);
    assert_eq!(checksum.0, 8_462_536_129_278_034_490);
}

fn chirp() -> Vec<[f32; 2]> {
    let times = (0..48_000_u16).map(|i| f64::from(i) / 48_000.0);
    #[expect(clippy::cast_possible_truncation, reason = "recordings are 32-bit")]
    let samples = times.map(|now| libm::sin(9e4 * now * now) as f32);
    samples.map(|sample| [sample, -sample * 0.5]).collect()
}

fn add_effects(checksum: &mut Checksum) {
    let from_to = |from: f64, to: f64| {
        json!({ "keys": [
            { "at": 0, "value": from, "ease": [0.4, 0, 0.6, 1] }, { "at": 3840, "value": to }
        ] })
    };
    let effects = [
        (
            "lowPass",
            json!({ "cutoffHz": from_to(300.0, 9000.0), "slope": "24dB" }),
        ),
        (
            "highPass",
            json!({ "cutoffHz": 50, "resonance": from_to(0.5, 3.0) }),
        ),
        ("bandPass", json!({ "cutoffHz": from_to(2000.0, 200.0) })),
        ("notch", json!({ "q": from_to(4.0, 0.3) })),
        (
            "equalizer",
            json!({
                "lowShelfGainDb": from_to(-6.0, 6.0), "midGainDb": from_to(9.0, -9.0),
                "highShelfHz": from_to(3000.0, 12_000.0), "highShelfGainDb": 4,
            }),
        ),
        (
            "compressor",
            json!({ "thresholdDb": from_to(-10.0, -40.0), "mix": 0.9 }),
        ),
        ("limiter", json!({ "gainDb": from_to(0.0, 20.0) })),
        (
            "delay",
            json!({
                "timeTicks": from_to(240.0, 700.0), "mode": "pingPong",
                "highCutHz": from_to(9000.0, 900.0), "mix": 0.5,
            }),
        ),
        (
            "reverb",
            json!({
                "decaySeconds": from_to(3.0, 0.5), "fasterDecayAboveHz": from_to(2000.0, 9000.0),
            }),
        ),
        (
            "distortion",
            json!({
                "driveDb": from_to(0.0, 30.0), "shape": "tube", "highCutHz": from_to(5000.0, 900.0),
            }),
        ),
        ("distortion", json!({ "shape": "fold" })),
        (
            "distortion",
            json!({ "shape": "hard", "mix": from_to(0.0, 1.0) }),
        ),
        (
            "bitcrusher",
            json!({ "sampleRateHz": from_to(20_000.0, 5000.0), "mix": 0.2 }),
        ),
        (
            "chorus",
            json!({ "delaySeconds": from_to(0.01, 0.04), "depth": 0.6 }),
        ),
        (
            "flanger",
            json!({ "rateHz": from_to(0.1, 5.0), "polarity": "negative" }),
        ),
        (
            "phaser",
            json!({
                "timing": "tempo", "cycleTicks": from_to(3840.0, 960.0),
                "centerHz": from_to(300.0, 3000.0),
            }),
        ),
        (
            "width",
            json!({ "width": from_to(0.0, 2.0), "bassMonoHz": from_to(300.0, 50.0) }),
        ),
    ];
    let chain = effects.map(|(name, settings)| json!({ "name": name, "settings": settings }));
    checksum.add(&play_through(&json!(chain), chirp()));

    let song = json!({ "length": 3840, "tracks": [silent_kick()] });
    let duck = json!({
        "name": "duck", "sidechain": "kick",
        "settings": { "depthDb": from_to(3.0, 24.0), "curve": from_to(-1.0, 1.0) },
    });
    checksum.add(&play_through_in(&song, &json!([duck]), chirp()));
}

fn add_synth(checksum: &mut Checksum) {
    let moving = json!({
        "glideSeconds": 0.05,
        "aPosition": slide(0.0, 360, 1.0),
        "aLevel": 0.6,
        "aSemitones": slide(0.0, 360, 7.0),
        "aUnison": 3,
        "aDetuneCents": slide(20.0, 360, 5.0),
        "aWidth": slide(0.0, 360, 1.0),
        "bLevel": 0.4,
        "bPan": slide(-1.0, 360, 1.0),
        "attackSeconds": 0.1,
        "decaySeconds": 0.2,
        "sustain": slide(1.0, 360, 0.4),
        "releaseSeconds": 0.2,
        "subLevel": 0.3,
        "subShape": "triangle",
        "noiseLevel": 0.1,
        "noiseColor": slide(-1.0, 360, 1.0),
        "filter1CutoffHz": slide(300.0, 360, 6000.0),
        "filter1Resonance": slide(6.0, 360, 1.0),
        "filter1Vowel": slide(1.0, 360, 0.0),
        "filter2Type": "highPass12",
        "filter2CutoffHz": 100,
        "filterRouting": "parallel",
        "envelope1ToFilter1Resonance": 4,
        "envelope2ToAPosition": -0.5,
        "lfo1ToFilter1Semitones": slide(0.0, 360, 24.0),
        "lfo1Timing": "tempo",
        "lfo1CycleTicks": slide(480.0, 360, 120.0),
        "lfo1Start": "song",
        "lfo2ToSemitones": 0.4,
        "lfo2RateHz": slide(3.0, 360, 9.0),
        "envelope2ToPan": 0.5,
        "lfo2Shape": "randomSmooth",
        "velocityToALevel": -0.1,
        "keyToFilter1Semitones": 6,
        "chanceToBSemitones": 0.2,
    });
    let ways = [
        json!({ "mode": "poly" }),
        json!({ "mode": "mono", "filter1DriveDb": 9 }),
        json!({ "mode": "choke", "fmAmount": 0.4, "ringAmount": 0.4, "sync": "on" }),
    ];
    let notes = [(0, 240, 33.0), (125, 235, 87.5)];
    let notes = notes.map(|(at, length, pitch)| note(at, length, pitch));
    let sounds = [
        ("shapes", "lowPass12"),
        ("pulse", "highPass24"),
        ("vowels", "bandPass"),
        ("bells", "notch"),
        ("organ", "comb"),
        ("digital", "vowel"),
    ];
    for ((table, filter), way) in sounds.into_iter().zip(ways.iter().cycle()) {
        let sound = json!({ "aTable": table, "filter1Type": filter });
        let settings = with(&with(&moving, &sound), way);
        checksum.add(&play("synth", &settings, &notes));
    }
}

fn add_sampler(checksum: &mut Checksum) {
    let moving = json!({
        "recording": "chirp",
        "rootPitch": slide(60.0, 1920, 61.0),
        "semitones": slide(-12.0, 1920, 24.0),
        "startSeconds": 0.1,
        "endSeconds": 0.9,
        "direction": "backward",
        "loopStartSeconds": 0.4,
        "loopEndSeconds": 0.5,
        "stops": "withNote",
        "glideSeconds": slide(0.1, 1920, 0.3),
        "attackSeconds": 0.05,
        "decaySeconds": 0.1,
        "sustain": slide(1.0, 1920, 0.5),
        "releaseSeconds": 0.2,
        "curve": slide(-1.0, 1920, 1.0),
        "velocityToLevel": slide(0.0, 1920, 1.0),
        "cutoffHz": slide(300.0, 1920, 9000.0),
        "resonance": slide(4.0, 1920, 0.7),
    });
    let recordings = Recordings::from([("chirp".to_owned(), chirp().into())]);
    let notes = [
        note(0, 960, 60.0),
        set(&note(700, 1220, 66.6), "velocity", 0.6),
    ];
    for (loops, mode) in [("off", "poly"), ("forward", "mono"), ("pingPong", "choke")] {
        let settings: Value = with(&moving, &json!({ "loop": loops, "mode": mode }));
        let song = solo("sampler", &settings, &notes);
        checksum.add(&render_song(
            &moonliner_sounds::library(),
            &song,
            &recordings,
        ));
    }
}

fn add_drums(checksum: &mut Checksum) {
    let settings = json!({ "variation": jump(0.0, 480, 0.8) });
    for (drum, pitch) in DRUMS {
        let hits = [(0, 0.0), (481, 1.5), (900, -2.0)].map(|(at, up)| note(at, 1, pitch + up));
        checksum.add(&play_start(SECOND, drum, &settings, &hits));
    }
}
