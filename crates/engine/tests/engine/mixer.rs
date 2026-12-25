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

/// Moves a knob over the second and third quarter note, and compares every sample.
#[test]
fn moves_a_knob_on_every_sample() {
    let level_at = |effect: &Value| {
        // A recording that is at full level all the time.
        let recordings = Recordings::from([("one".to_owned(), vec![[1.0; 2]; 96_000].into())]);
        let mut song = song(&json!({
            "recordings": [{ "id": "one", "file": "one.wav" }],
            "audioTracks": [{
                "id": "a",
                "clips": [{ "at": 0, "length": 3840, "recording": "one" }],
            }],
        }));
        song["audioTracks"][0]["channel"] = json!({ "effects": [effect] });
        render_with(&song, &[], &recordings).0
    };
    let times = json!({ "keys": [{ "at": 960, "value": 1 }, { "at": 2880, "value": 4 }] });

    let evenly = level_at(&json!({ "name": "test/volume", "settings": { "times": times } }));
    let by_ratio = level_at(&json!({
        "name": "test/volume", "settings": { "timesByRatio": times, "moves": "byRatio" }
    }));
    for i in (0..4 * QUARTER).step_by(7) {
        let moved = f64::from(u32::try_from(i.saturating_sub(QUARTER)).unwrap()) / 48_000.0;
        let moved = moved.min(1.0);
        let close = |actual: f64, expected: f64| (actual - expected).abs() < 1e-9;
        assert!(close(evenly[i][0], 1.0 + 3.0 * moved), "at {i}");
        assert!(close(by_ratio[i][0], libm::pow(4.0, moved)), "at {i}");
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
