//! How sounds come together.

use moonliner_engine::Recordings;
use serde_json::{Value, json};

use crate::studio::{
    QUARTER, assert_near, click, peak, render, render_with, renderer, song, sounding, tone,
};

fn tracks(tracks: &[Value]) -> Value {
    song(&json!({ "tracks": tracks }))
}

#[test]
fn follows_the_volume_of_each_place() {
    let quiet = json!({ "gainDb": -20 });
    let bus = json!({ "output": "bus" });
    let in_track = tracks(&[click("a", &quiet)]);
    let mut in_bus = tracks(&[click("a", &bus)]);
    in_bus["buses"] = json!([{ "id": "bus", "channel": quiet }]);
    let mut in_master = tracks(&[click("a", &json!({}))]);
    in_master["master"] = quiet;
    for song in [in_track, in_bus, in_master] {
        assert_near(peak(&render(&song)), 0.1);
    }
}

#[test]
fn keeps_the_same_power_as_a_sound_moves() {
    let at = |pan: f64| {
        let audio = render(&tracks(&[click("a", &json!({ "pan": pan }))]));
        audio[QUARTER]
    };
    assert_eq!(at(0.0), [1.0, 1.0]);
    assert_eq!(at(-1.0)[1], 0.0);
    assert_eq!(at(1.0)[0], 0.0);
    for pan in [-1.0, -0.5, 0.3, 1.0] {
        let [left, right] = at(pan);
        assert_near(libm::hypot(left, right), 2.0_f64.sqrt());
        assert!((right > left) == (pan > 0.0), "at {pan}");
    }
}

/// The level of a sound that is always at full level, after an effect that changes its
/// volume.
fn levels(tempo: &Value, settings: &Value) -> Vec<f64> {
    let recordings = Recordings::from([("one".to_owned(), vec![[1.0; 2]; 400_000].into())]);
    let clip = json!({ "at": 0, "length": 3840, "recording": "one" });
    let volume = json!({ "name": "test/volume", "settings": settings });
    let song = song(&json!({
        "tempo": tempo,
        "recordings": [{ "id": "one", "file": "one.wav" }],
        "audioTracks": [{
            "id": "a", "clips": [clip], "channel": { "effects": [volume] }
        }],
    }));
    let audio = render_with(&song, &[], &recordings).0;
    audio.iter().map(|frame| frame[0]).collect()
}

#[test]
fn moves_a_knob_on_every_sample() {
    let times = json!({ "keys": [{ "at": 960, "value": 1 }, { "at": 2880, "value": 4 }] });
    let evenly = levels(&json!(120), &json!({ "times": times }));
    let by_ratio = json!({ "timesByRatio": times, "moves": "byRatio" });
    let by_ratio = levels(&json!(120), &by_ratio);
    // The clip fades out in the last 96 samples.
    for (i, now) in (0..4 * QUARTER - 96).zip(0_u32..).step_by(7) {
        // The part of the way from the first key to the second.
        let way = ((f64::from(now) - 24_000.0) / 48_000.0).clamp(0.0, 1.0);
        assert!((evenly[i] - (1.0 + 3.0 * way)).abs() < 1e-9, "at {i}");
        assert!((by_ratio[i] - libm::pow(4.0, way)).abs() < 1e-9, "at {i}");
    }
}

/// Whatever the tempo does, a knob is halfway between two keys on the beat that is halfway
/// between them, and moves evenly from beat to beat.
#[test]
fn moves_a_knob_with_the_beat() {
    let times = json!({ "keys": [{ "at": 0, "value": 0 }, { "at": 3840, "value": 4 }] });
    let sudden = json!({ "keys": [
        { "at": 0, "value": 60, "ease": "hold" }, { "at": 1920, "value": 240 }
    ] });
    let smooth = json!({ "keys": [{ "at": 0, "value": 60 }, { "at": 3840, "value": 180 }] });
    // Where the third quarter note starts: after two seconds, or after the integral of one
    // over the tempo, which is twice the logarithm of 2.
    let third_beats = [96_000, 66_542];
    for (tempo, third_beat) in [sudden, smooth].iter().zip(third_beats) {
        let levels = levels(tempo, &json!({ "times": times }));
        assert_near(levels[third_beat], 2.0);
    }
}

/// A quarter note lasts one second at 60 beats per minute, and half as long at 120.
#[test]
fn follows_the_tempo_with_a_length_in_ticks() {
    let tempo = json!({ "keys": [
        { "at": 0, "value": 60, "ease": "hold" }, { "at": 960, "value": 120 },
        { "at": 2880, "value": 120 }, { "at": 3840, "value": 240 },
    ] });
    let levels_with = |ticks: Value| {
        let settings = json!({ "timesInTicks": ticks, "moves": "withTempo" });
        levels(&tempo, &settings)
    };
    let still = levels_with(json!(960));
    assert_near(still[47_999], 1.0);
    assert_near(still[48_000], 0.5);
    assert_near(still[96_000], 0.5);
    // The integral of one over the tempo from 120 to 180 over half a beat.
    let at_180 = 96_000 + 9_732;
    assert_near(still[at_180], 1.0 / 3.0);

    let moving = levels_with(json!({ "keys": [
        { "at": 960, "value": 960 }, { "at": 2880, "value": 1920 },
    ] }));
    assert_near(moving[47_999], 1.0);
    assert_near(moving[72_000], 0.75);
    assert_near(moving[96_000], 1.0);
    assert_near(moving[at_180], 2.0 / 3.0);
}

#[test]
fn never_leaves_the_range_of_a_knob() {
    // Rounding would take this pan past the left speaker, and the square root of a negative
    // number isn't one.
    let pan = json!({ "keys": [
        { "at": 1001, "value": 0.639_999_999_999_999_9 }, { "at": 3438, "value": -1 },
    ] });
    let mut song = tracks(&[tone("a", &json!({ "pan": pan }))]);
    song["tempo"] = json!(90);
    assert!(
        render(&song)
            .iter()
            .flatten()
            .all(|sample| sample.is_finite())
    );
}

/// A track that is muted with `hold`, for example. It fades before the moment, and so what starts
/// then is at its full level, as the next test says.
#[test]
fn never_clicks_when_a_volume_or_a_pan_jumps() {
    let jump_at = |at: u32, from: f64, to: f64| {
        json!({ "keys": [
            { "at": 0, "value": from, "ease": "hold" }, { "at": at, "value": to },
        ] })
    };
    let jump = |from, to| jump_at(1923, from, to);
    let gain = |from, to| json!({ "gainDb": jump(from, to) });
    let mut held = tracks(&[tone("a", &json!({}))]);
    held["tracks"][0]["notes"][0]["gainDb"] = jump(0.0, -96.0);
    let mut sent = tracks(&[tone("a", &json!({ "gainDb": -96 }))]);
    sent["buses"] = json!([{ "id": "bus" }]);
    sent["tracks"][0]["channel"] =
        json!({ "sends": [{ "to": "bus", "gainDb": jump(-96.0, 0.0) }] });
    for song in [
        tracks(&[tone("a", &gain(0.0, -96.0))]),
        tracks(&[tone("a", &gain(-96.0, 0.0))]),
        // This fade starts in the first block of the song.
        tracks(&[tone("a", &json!({ "gainDb": jump_at(5, 0.0, -96.0) }))]),
        tracks(&[tone("a", &json!({ "pan": jump(-1.0, 1.0) }))]),
        tracks(&[tone("a", &json!({ "pan": jump(0.0, 1.0) }))]),
        held,
        sent,
    ] {
        let audio = render(&song);
        // The corners of the tone itself are at most 0.005 where it is the loudest, and a jump from
        // full level has one of up to 1.
        for frames in audio[..4 * QUARTER].windows(3) {
            let corner =
                [0, 1].map(|side| frames[0][side] - 2.0 * frames[1][side] + frames[2][side]);
            assert!(peak(&[corner]) < 0.05, "{corner:?} in {song}");
        }
        let right = |quarter: usize| {
            let audio = audio[quarter * QUARTER..].iter().take(QUARTER);
            peak(&audio.map(|[_, right]| [*right; 2]).collect::<Vec<_>>())
        };
        assert!((right(0) - right(3)).abs() > 0.4, "nothing jumps in {song}");
    }
}

/// The note clicks on its first sample, and the fade has to be over by then at any tempo.
#[test]
fn jumps_on_the_sample_of_a_note() {
    for tempo in 60..200 {
        let gain = json!({ "keys": [
            { "at": 0, "value": -96, "ease": "hold" }, { "at": 960, "value": 0 },
        ] });
        let mut song = tracks(&[click("a", &json!({ "gainDb": gain }))]);
        song["tempo"] = json!(tempo);
        assert_near(peak(&render(&song)), 1.0);
    }
}

#[test]
fn sends_a_copy_to_a_shared_effect() {
    let sends = json!({ "sends": [{ "to": "echo", "gainDb": -20 }] });
    let mut song = tracks(&[click("a", &sends)]);
    let echo = json!({ "name": "test/echo", "settings": { "seconds": 0.25 } });
    song["buses"] = json!([{ "id": "echo", "channel": { "effects": [echo] } }]);
    let audio = render(&song);
    assert_eq!(sounding(&audio), [QUARTER, QUARTER + 12_000]);
    assert_near(audio[QUARTER][0], 1.1);
    assert_near(audio[QUARTER + 12_000][0], 0.05);
}

#[test]
fn lets_an_effect_ring_out_after_the_song() {
    let echo = |seconds| json!({ "name": "test/echo", "settings": { "seconds": seconds } });
    let mut song = tracks(&[click("a", &json!({ "effects": [echo(1.0)] }))]);
    song["master"] = json!({ "effects": [echo(2.0)] });
    // The song lasts 4 quarter notes, and the last repeat of a repeat is after 6 more.
    assert_eq!(sounding(&render(&song)).last(), Some(&(7 * QUARTER)));
}

#[test]
fn rings_out_after_a_sound_that_only_an_effect_hears() {
    let echo = json!({ "name": "test/echo", "settings": { "seconds": 1.0 } });
    let hear = json!({ "name": "test/add-sidechain", "sidechain": "late" });
    let mut song = tracks(&[
        click("early", &json!({ "effects": [hear, echo] })),
        click("late", &json!({})),
    ]);
    song["tracks"][1]["notes"][0]["at"] = json!(2880);
    assert_eq!(sounding(&render(&song)).last(), Some(&(5 * QUARTER)));
}

#[test]
fn hears_a_sidechain_before_its_volume() {
    let listener = json!({
        "effects": [{ "name": "test/add-sidechain", "sidechain": "kick" }]
    });
    let quiet = json!({ "gainDb": -96, "pan": -1 });
    let mut song = tracks(&[click("bass", &listener), click("kick", &quiet)]);
    song["tracks"][0]["notes"] = json!([]);
    assert_eq!(sounding(&render(&song)), [QUARTER]);
    assert_near(render(&song)[QUARTER][1], 1.0);
}

/// Every way in which sound that is late can meet sound that isn't.
#[test]
fn keeps_everything_in_time_around_effects_that_look_ahead() {
    let late = json!({ "name": "test/look-ahead" });
    let hear = |id| json!({ "name": "test/add-sidechain", "sidechain": id });
    // Open for the time of the click, and closed for the rest of the song.
    let open = json!({ "keys": [
        { "at": 0, "value": 0, "ease": "hold" },
        { "at": 960, "value": 1, "ease": "hold" },
        { "at": 961, "value": 0 },
    ] });
    let gate = json!({ "name": "test/volume", "settings": { "times": open } });
    let fader = json!({ "keys": [
        { "at": 0, "value": -96, "ease": "hold" },
        { "at": 960, "value": 0, "ease": "hold" },
        { "at": 961, "value": -96 },
    ] });

    let mut song = tracks(&[
        click("dry", &json!({})),
        click("late", &json!({ "effects": [late] })),
        click(
            "very-late",
            &json!({ "effects": [late, late, late], "output": "bus" }),
        ),
        click("gated", &json!({ "effects": [late, gate] })),
        click("faded", &json!({ "effects": [late], "gainDb": fader })),
        click("hears-late", &json!({ "effects": [hear("late")] })),
        click("late-hears-dry", &json!({ "effects": [late, hear("dry")] })),
        click("sent", &json!({ "sends": [{ "to": "bus" }] })),
    ]);
    song["buses"] = json!([{ "id": "bus", "channel": { "effects": [late] } }]);
    song["master"] = json!({ "effects": [late] });

    let ids = [
        "dry",
        "late",
        "very-late",
        "gated",
        "faded",
        "hears-late",
        "late-hears-dry",
        "sent",
        "bus",
    ];
    let (mix, sources) = render_with(&song, &ids, &Recordings::new());
    for id in ids {
        assert_eq!(sounding(&sources[id]), [QUARTER], "{id}");
    }
    assert_eq!(sounding(&mix), [QUARTER]);
    // Eight tracks, of which two also hear another one, and one is also sent to the bus.
    assert_near(peak(&mix), 11.0);
}

#[test]
fn adds_up_to_exactly_the_mix() {
    let mut song = tracks(&[
        tone("a", &json!({ "gainDb": -7.3, "pan": 0.31 })),
        tone(
            "b",
            &json!({ "gainDb": -11.9, "pan": -0.77, "output": "bus" }),
        ),
        click("c", &json!({ "gainDb": -3.1, "output": "bus" })),
    ]);
    song["tracks"][1]["notes"][0]["pitch"] = json!(61.7);
    song["buses"] = json!([{ "id": "bus", "channel": { "gainDb": -1.7 } }]);
    let (mix, sources) = render_with(&song, &["a", "bus"], &Recordings::new());
    for (i, frame) in mix.iter().enumerate() {
        for side in 0..2 {
            let sum = sources["a"][i][side] + sources["bus"][i][side];
            assert_eq!(frame[side], sum, "at {i}");
        }
    }
}

#[test]
fn changes_only_the_track_that_was_edited() {
    let bus = json!({ "output": "bus" });
    let mut before = tracks(&[tone("a", &json!({})), tone("b", &bus), click("c", &bus)]);
    before["buses"] = json!([{ "id": "bus" }]);

    let mut after = before.clone();
    after["tracks"][1]["notes"][0]["pitch"] = json!(50);
    after["tracks"].as_array_mut().unwrap().reverse();
    after["tracks"]
        .as_array_mut()
        .unwrap()
        .insert(1, tone("new", &json!({})));

    let render = |song| render_with(song, &["a", "b", "c", "bus"], &Recordings::new()).1;
    let (before, after) = (render(&before), render(&after));
    for (id, stays) in [("a", true), ("b", false), ("c", true), ("bus", false)] {
        assert_eq!(before[id] == after[id], stays, "{id}");
    }
}

#[test]
fn knows_how_much_is_left() {
    let mut renderer = renderer(&song(&json!({})), &Recordings::new()).unwrap();
    let blocks = 4 * QUARTER / 64;
    assert_eq!(renderer.len(), blocks);
    renderer.next();
    assert_eq!(renderer.len(), blocks - 1);
    assert_eq!(renderer.count(), blocks - 1);
}
