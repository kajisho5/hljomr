//! EXP1533–1750. Adjust two existing radiation paths at setup only.
use super::{Bank, ease};

pub(super) fn voice(b: &mut Bank, key: u8, rail_cut: f32, prompt_cut: f32) {
    let k = f64::from(key);
    b.rail_gain *= 1. - rail_cut * ease((k - 78.) / 7.) as f32;
    // Preserve the body, tail and negative (already subdued) attacks.
    b.bloom.prompt -= b.bloom.prompt.max(0.) * prompt_cut * ease((k - 89.) / 10.) as f32;
}

// This coefficient is a listening hypothesis, not a physical damper.
// Normalize the existing dissipative operator by its fundamental weight.
// A slow repeat or a fresh strike must not change the free decay.
pub(super) fn overlap(key: u8, seconds: f64, omega: f64, weight: f32) -> f32 {
    // Estimated phase since the last key-down. Reject the opposing half-cycle.
    let turns = seconds * omega / std::f64::consts::TAU;
    let aligned = ease((0.25 - (turns - turns.round()).abs()) / 0.17);
    510. * (aligned * ease((f64::from(key) - 78.) / 7.) * ease((0.42 - seconds) / 0.20)) as f32
        / weight
}

#[test]
fn repeat_window() {
    let mut p = super::Live::new(48000, 2., 1.).unwrap();
    let i = 87 - 21;
    for model in [1750, 1531] {
        assert!(p.prepare_profile(model));
        p.silence();
        for gap in [0usize, 8640, 24000, 8659] {
            p.process(&mut vec![[0.; 3]; gap.saturating_sub(700)]);
            assert!(p.note_on(87, 72));
            assert_eq!(p.banks[i].overlap > 0., model == 1750 && gap == 8640);
            assert!(p.banks[i].overlap * p.piano.keys[i].string.pad[0] as f32 <= 510.01);
            p.process(&mut [[0.; 3]; 700]);
            assert_eq!(p.banks[i].overlap, 0.);
            p.note_off(87);
        }
    }
}

#[cfg(test)]
mod study;

// EXP1759: bounded changes to the direct pickup only. No frequency, bridge,
// hammer, timing or force changes. Each tuple is (overall, second, late).
pub(super) fn even_readout(b: &mut Bank, key: u8) {
    let (gain, octave, late) = match key {
        46 => (1.08, 1., 1.06),
        57 => (0.91, 1., 0.93),
        59 | 65 => (1.08, 1., 1.),
        69 => (0.94, 1., 1.),
        73 => (1.07, 1., 1.),
        74 => (0.94, 1., 1.),
        80 => (1.05, 1.16, 1.),
        81 => (0.87, 0.90, 1.),
        85 => (1.03, 0.68, 1.),
        86 => (1., 1.15, 1.),
        91 => (1., 0.75, 0.88),
        92 => (1., 1.15, 1.14),
        93 => (1., 1., 0.92),
        _ => return,
    };
    b.second *= octave;
    b.bloom.prompt *= gain;
    b.bloom.body *= gain;
    b.bloom.rest *= gain * late;
    b.bloom.clear();
}
