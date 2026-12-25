//! The width.

use serde_json::{Value, json};

use crate::{
    measure::{amount, assert_fades, unsqueezed},
    studio::{SONG, late_click, noise, play_through},
};

fn width(settings: &Value) -> Value {
    json!([{ "name": "width", "settings": settings }])
}

const HEARD: [f64; 5] = [30.0, 100.0, 200.0, 1000.0, 8000.0];

#[test]
fn leaves_a_mono_sound_exactly_as_it_is() {
    let input: Vec<_> = noise().take(SONG / 2).collect();
    let audio = play_through(&width(&json!({ "width": 2 })), input.clone());
    for (frame, input) in audio.iter().zip(input) {
        assert!(
            frame
                .iter()
                .zip(input)
                .all(|(out, sample)| *out - f64::from(sample) == 0.0)
        );
    }
}

#[test]
fn widens_the_difference_but_not_the_bass() {
    for times in [0.0, 0.5, 2.0] {
        let settings = json!({ "width": times, "bassMonoHz": 200 });
        let answer = play_through(&width(&settings), vec![[1.0, -1.0]]);
        for hertz in HEARD {
            // A high-pass filter of the first order.
            let ratio = unsqueezed(hertz) / unsqueezed(200.0);
            let expected = times * ratio / libm::hypot(1.0, ratio);
            for level in amount(&answer, hertz) {
                assert!((level - expected).abs() < 1e-3, "{level} at {hertz} Hz");
            }
        }
    }
}

/// Only the bass of a sound on one side may get to the other.
#[test]
fn keeps_a_sound_on_its_side() {
    let settings = json!({ "width": 1, "bassMonoHz": 200 });
    for side in [0, 1] {
        let mut click = [0.0; 2];
        click[side] = 1.0;
        let answer = play_through(&width(&settings), vec![click]);
        for hertz in HEARD {
            let ratio = unsqueezed(hertz) / unsqueezed(200.0);
            let level = amount(&answer, hertz)[1 - side];
            let expected = 0.5 / libm::hypot(1.0, ratio);
            assert!((level - expected).abs() < 1e-3, "{level} at {hertz} Hz");
        }
    }
}

#[test]
fn rings_out_after_the_song() {
    let click = late_click().into_iter().map(|[left, right]| [left, -right]);
    let audio = play_through(&width(&json!({ "bassMonoHz": 40 })), click.collect());
    assert_fades(&audio[SONG..]);
}
