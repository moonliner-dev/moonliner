//! The same score has to give the same audio everywhere.

use serde_json::json;

use crate::studio::{click, render, song, tone};

/// Continuous integration runs this on Linux, macOS and Windows, and on both Intel and
/// ARM processors. The number may only change together with a change to the sound that is
/// intended and that another test covers.
#[test]
fn gives_the_same_audio_on_every_computer() {
    let moving = json!({ "keys": [
        { "at": 0, "value": -30, "ease": [0.4, 0, 0.6, 1] }, { "at": 1920, "value": 0 }
    ] });
    let mut song = song(&json!({ "tracks": [
        tone("a", &json!({ "gainDb": moving, "pan": 0.3, "sends": [{ "to": "echo" }] })),
        click("b", &json!({ "effects": [{ "name": "test/look-ahead" }] })),
    ] }));
    song["tracks"][0]["notes"][0]["bend"] =
        json!({ "keys": [{ "at": 480, "value": 0 }, { "at": 1920, "value": -7.3 }] });
    song["tempo"] = json!({ "keys": [{ "at": 0, "value": 97 }, { "at": 3840, "value": 131 }] });
    song["buses"] = json!([{ "id": "echo", "channel": { "effects": [{ "name": "test/echo" }] } }]);

    let bytes = render(&song)
        .into_iter()
        .flatten()
        .flat_map(|sample| sample.to_bits().to_le_bytes());
    // FNV-1a, a checksum that is short enough to write here.
    let checksum = bytes.fold(0xcbf2_9ce4_8422_2325, |hash: u64, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    });
    assert_eq!(checksum, 0xc526_31a9_d221_d184);
}
