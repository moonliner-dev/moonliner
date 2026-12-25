//! How well a track can be told from the others.

use moonliner_report::Clearance;
use serde_json::{Value, json};

use crate::studio::{BAR, QUARTER, assert_near, find, held, report, track};

fn clearance(fields: &Value, id: &str) -> Clearance {
    let report = report(fields);
    let clearance = find(&report, id).clearance.clone();
    clearance.expect("the track can be heard")
}

#[test]
fn finds_a_track_that_is_buried_under_another() {
    for (gain_db, level, buried) in [(-20, -20.0, 100.0), (6, 6.0, 0.0)] {
        // Both play the same sound, so they are as far apart in every place of the ear.
        let song = json!({ "tracks": [
            held("under", 60, &json!({ "gainDb": gain_db })),
            held("over", 60, &json!({})),
            held("elsewhere", 96, &json!({ "gainDb": -30 })),
        ] });
        let clearance = clearance(&song, "under");
        assert_near(Some(clearance.level), level, 1.5);
        assert_near(Some(clearance.buried), buried, 5.0);
        let hider = (buried > 0.0).then(|| "over".to_owned());
        assert_eq!(clearance.hidden_by, hider);
    }
}

#[test]
fn says_for_how_much_of_the_time_a_track_is_buried() {
    // The other track plays in the second of two bars.
    let song = json!({ "tracks": [
        held("lead", 60, &json!({ "gainDb": -20 })),
        track("pad", "synth", &[(BAR, BAR, 60)], &json!({})),
    ] });
    assert_near(Some(clearance(&song, "lead").buried), 50.0, 5.0);
}

#[test]
fn does_not_hold_the_echo_of_a_track_against_it() {
    let song = |sends: Value| {
        json!({
            "tracks": [
                held("lead", 60, &json!({ "gainDb": -12, "sends": sends })),
                held("pad", 84, &json!({ "sends": [{ "to": "hall", "gainDb": -40 }] })),
            ],
            "buses": [{ "id": "hall", "channel": { "gainDb": 12 , "effects": [
                { "name": "reverb", "settings": { "mix": 1 } }
            ] } }],
        })
    };
    let dry = clearance(&song(json!([])), "lead").level;
    let wet = clearance(&song(json!([{ "to": "hall" }])), "lead").level;
    assert_near(Some(wet), dry, 1.0);
}

#[test]
fn stays_the_same_if_the_song_starts_50_milliseconds_later() {
    let song = |start: u32| {
        let beats = |every: u32, pitch: u8| -> Vec<_> {
            let times = (0..2 * BAR).step_by(every as usize);
            times.map(|at| (start + at, every / 2, pitch)).collect()
        };
        json!({ "length": start + 2 * BAR, "tracks": [
            track("kick", "kick", &beats(QUARTER, 31), &json!({})),
            track("hat", "hat", &beats(QUARTER / 4, 60), &json!({ "gainDb": -10 })),
            track("bass", "synth", &beats(QUARTER / 2, 36), &json!({ "gainDb": -6 })),
            track("lead", "synth", &beats(QUARTER / 2, 72), &json!({ "gainDb": -12 })),
            track("pad", "synth", &[(start, 2 * BAR, 69)], &json!({ "gainDb": -9 })),
        ] })
    };
    // At 120 beats per minute, this is a twentieth of a second.
    let (now, later) = (report(&song(0)), report(&song(96)));
    for (now, later) in now.tracks.iter().zip(&later.tracks) {
        let [now, later] = [now, later].map(|track| track.clearance.clone().unwrap());
        assert_near(Some(later.level), now.level, 0.5);
        assert_near(Some(later.buried), now.buried, 4.0);
    }
}
