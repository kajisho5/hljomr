//! EXP1525–1527. All inverse fitting is done offline. Only the velocity
//! interpolation and the reciprocal bridge weight are needed for playback.
use super::continuity_data::{ANCHORS, FIT};

pub(super) fn bridge(note: u8) -> f64 {
    FIT.iter()
        .find(|entry| entry.0 == note)
        .map_or(1., |entry| entry.1)
}

pub(super) fn pickup(note: u8, v: u8) -> f32 {
    let Some((_, _, gain)) = FIT.iter().find(|entry| entry.0 == note) else {
        return 1.;
    };
    for (i, pair) in ANCHORS.windows(2).enumerate() {
        if v <= pair[1] {
            let t = f32::from(v.saturating_sub(pair[0])) / f32::from(pair[1] - pair[0]);
            return gain[i] + (gain[i + 1] - gain[i]) * t;
        }
    }
    gain[gain.len() - 1]
}

#[test]
fn anchors_are_bounded_and_return_exactly() {
    assert!(ANCHORS.windows(2).all(|x| x[0] < x[1]));
    for &(note, weight, values) in FIT {
        assert!((0.5..=2.).contains(&weight));
        for (v, g) in ANCHORS.into_iter().zip(values) {
            assert!((pickup(note, v) - g).abs() < 1e-6);
        }
        for v in 0..=127 {
            assert!((0.09999..=1.).contains(&pickup(note, v)));
        }
    }
    assert_eq!(pickup(21, 76), 1.);
    assert_eq!(bridge(21), 1.);
}
