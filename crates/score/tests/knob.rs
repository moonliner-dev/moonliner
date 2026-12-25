//! How a knob moves between its keys.

use moonliner_score::Knob;
use serde_json::json;

/// The corners of a knob whose first key is 100 at tick 500, and whose second is 200 at tick
/// 1500.
fn corners(ease: &serde_json::Value) -> Vec<(f64, f64)> {
    let knob = json!({
        "keys": [{ "at": 500, "value": 100, "ease": ease }, { "at": 1500, "value": 200 }]
    });
    let knob: Knob = serde_json::from_value(knob).expect("the knob has the right shape");
    knob.corners(|value| value)
}

#[test]
fn runs_straight_from_key_to_key() {
    let straight = [(500.0, 100.0), (1500.0, 200.0)];
    assert_eq!(corners(&json!("linear")), straight);
}

#[test]
fn holds_until_the_next_key() {
    let steps = [(500.0, 100.0), (1500.0, 100.0), (1500.0, 200.0)];
    assert_eq!(corners(&json!("hold")), steps);
}

#[test]
fn follows_a_bezier_curve_as_in_css() {
    // The values that browsers give for `ease-in-out` at each quarter of the time.
    let line = corners(&json!([0.42, 0, 0.58, 1]));
    for (time, expected) in [(750.0, 0.129_16), (1000.0, 0.5), (1250.0, 0.870_84)] {
        let after = line.partition_point(|&(at, _)| at < time);
        let ((start, from), (end, to)) = (line[after - 1], line[after]);
        let value = from + (to - from) * (time - start) / (end - start);
        let expected = 100.0 + 100.0 * expected;
        assert!((value - expected).abs() < 0.05, "{value} at {time}");
    }
    assert!(line.is_sorted(), "it never turns back");
}

#[test]
fn stays_where_it_is_with_one_value() {
    assert_eq!(Knob::from(5.0).corners(|value| value), [(0.0, 5.0)]);
}

#[test]
fn draws_the_same_shape_on_another_scale() {
    let knob = json!({ "keys": [
        { "at": 0, "value": 1, "ease": [0.3, 0.3, 0.7, 0.7] }, { "at": 640, "value": 100 },
    ] });
    let knob: Knob = serde_json::from_value(knob).unwrap();
    // This bezier curve is a straight line. On a scale of tens, 1 is at 0 and 100 at 2.
    for (at, height) in knob.corners(libm::log10) {
        assert!((height - at / 320.0).abs() < 1e-9, "{height} at {at}");
    }
}
