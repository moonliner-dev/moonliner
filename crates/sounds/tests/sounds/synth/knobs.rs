//! What is true of every knob.

use moonliner_engine::{Moves, Values};
use serde_json::{Value, json};

use super::{note, render};
use crate::measure::{difference, sharpness};
use crate::studio::{jump, set, with};

/// Settings that let a knob change something in the middle of a note.
fn base(knob: &str) -> Value {
    let base = json!({
        "aStart": "same", "bStart": "same", "bLevel": 0.3, "subLevel": 0.3, "filter1Type": "lowPass12", "filter2Type": "bandPass",
        "filterRouting": "parallel", "level": 0.8, "sustain": 0.5, "decaySeconds": 0.1,
        "lfo1RateHz": 1, "lfo1Phase": 0.2, "lfo1ToLevel": 0.1,
        "lfo2RateHz": 1, "lfo2Phase": 0.2, "lfo2ToPan": 0.1,
        "envelope1Sustain": 0.5, "envelope1DecaySeconds": 0.1, "envelope1ToALevel": -0.2,
        "envelope2Sustain": 0.5, "envelope2DecaySeconds": 0.1, "envelope2ToBLevel": 0.2,
    });
    let (part, stage) = knob.split_at(knob.find("Seconds").unwrap_or(knob.len()));
    if knob.contains("Vowel") {
        return set(&base, "filter1Type", "vowel");
    } else if knob.contains("Detune") || knob.contains("Width") {
        return with(&base, &json!({ "aUnison": 2, "bUnison": 2 }));
    } else if let Some(lfo) = knob.strip_suffix("CycleTicks") {
        return set(&base, &format!("{lfo}Timing"), "tempo");
    } else if stage.is_empty() || part.starts_with("lfo") {
        return base;
    }
    // The stage of an envelope has to last until the knob jumps.
    set(&base, knob, 0.1)
}

/// Noise can't click, because it does nothing else.
#[test]
fn never_clicks_when_any_knob_jumps() {
    let instruments = moonliner_sounds::library().describe_instruments();
    let synth = instruments
        .iter()
        .find(|instrument| instrument.name == "synth");
    for setting in &synth.expect("the library has the synth").settings {
        let Values::Number {
            lowest,
            highest,
            moves,
            ..
        } = setting.values
        else {
            continue;
        };
        if moves == Moves::Never {
            continue;
        }
        let name = &setting.name;
        if name.to_lowercase().contains("noise") {
            continue;
        }
        // A whole turn is the same as none.
        let highest = if name.ends_with("Phase") {
            0.5
        } else {
            highest
        };
        // The second note slides in from the first.
        let play = |value: Value| {
            let mut notes = [note(0, 40, 80.0), note(40, 160, 110.0)];
            notes[1]["velocity"] = json!(0.8);
            render(&with(&base(name), &json!({ name: value })), &notes)
        };
        let [_, audio] = [(lowest, highest), (highest, lowest)].map(|(from, to)| {
            let audio = play(jump(from, 120, to));
            // A sound that jumps to silence has a corner of up to 1.
            let [before, during, after] =
                [&audio[1500..2900], &audio[2900..3500], &audio[3500..4900]].map(sharpness);
            let furthest = 1.2 * before.max(after) + 0.05;
            assert!(during < furthest, "{during} from {name} at {to}");
            audio
        });
        // An envelope that is short has gone on by then, but one that is long has not.
        let still = play(json!(highest));
        let end = audio.len().min(still.len());
        let change = difference(&audio[3000..end], &still[3000..end]);
        assert!(change > 0.01, "{name} only changes {change}");
    }
}
