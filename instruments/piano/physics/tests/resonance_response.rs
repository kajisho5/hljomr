#![cfg(feature = "live")]

use nocturne_physics::live::Live;

fn player(sr: u32, mode: u8) -> Live {
    let mut v = Live::new(sr, 2., 1.).unwrap();
    match mode {
        0 => v.stage_response(),
        1 => v.resonant_response(false),
        _ => v.resonant_response(true),
    }
    assert!(v.prepare_profile(1761));
    v.reset();
    assert!(v.action(0., 0., 0.25));
    v
}

fn block(v: &mut Live, count: usize, chunk: usize) -> Vec<[f32; 3]> {
    let mut y = vec![[0.; 3]; count];
    for z in y.chunks_mut(chunk) {
        v.process(z);
    }
    assert!(y.iter().flatten().all(|a| a.is_finite()));
    y
}

fn energy(x: &[[f32; 3]]) -> f64 {
    x.iter()
        .map(|s| f64::from(0.84 * (s[0] + s[1]) + 0.86 * s[2]).powi(2))
        .sum::<f64>()
        / x.len() as f64
}

#[test]
fn exchange_preserves_prompt_and_reduces_late_unison() {
    for sr in [44100, 48000, 96000] {
        let n = sr as usize;
        let response = |mode| {
            let mut v = player(sr, mode);
            assert!(v.score_on(68, 76));
            let x = block(&mut v, n * 12 / 10, 32);
            (
                energy(&x[n / 25..n / 5]),
                energy(&x[n * 9 / 10..n * 11 / 10]),
            )
        };
        let (a, b) = response(0);
        for mode in [1, 2] {
            let (x, y) = response(mode);
            assert!((0.75..1.25).contains(&(x / a)), "attack {sr} {mode}");
            assert!((0.05..0.9).contains(&(y / b)), "late {sr} {mode} {}", y / b);
        }
    }
}

#[test]
fn pedal_and_repeated_notes_are_independent_of_chunk_size() {
    let play = |size| {
        let mut v = player(48000, 2);
        let mut y = Vec::new();
        for (pedal, key) in [(127, 48), (127, 60), (127, 68), (64, 68), (45, 72), (0, 65)] {
            v.control(64, pedal);
            assert!(v.score_on(key, 95));
            y.extend(block(&mut v, 4000, size));
            v.score_release(key, 64);
            y.extend(block(&mut v, 4700, size));
        }
        v.reset();
        assert_eq!(energy(&block(&mut v, 2048, size)), 0.);
        y
    };
    let a = play(32);
    let b = play(29);
    let peak = a
        .iter()
        .flatten()
        .zip(b.iter().flatten())
        .map(|(x, y)| (x - y).abs())
        .fold(0f32, f32::max);
    assert!(peak < 1e-5, "block error {peak}");
}

#[test]
fn restore_stage_after_resonant_setup() {
    let mut v = player(48000, 2);
    v.stage_response();
    assert!(v.prepare_profile(1761));
    v.set_environment(20., 50., 0., 440).unwrap();
    v.reset();
    let mut old = player(48000, 0);
    for k in [45, 52, 68, 76, 84] {
        assert!(v.score_on(k, 98) && old.score_on(k, 98));
    }
    let a = block(&mut v, 16000, 32);
    let b = block(&mut old, 16000, 32);
    let delta = a
        .iter()
        .flatten()
        .zip(b.iter().flatten())
        .map(|(x, y)| (x - y).abs())
        .fold(0f32, f32::max);
    assert!(delta < 1e-6, "after reset {delta}");
}

#[test]
fn transverse_branch_is_chunk_independent_and_resets() {
    let play = |timber, size| {
        let mut v = player(48000, 1);
        v.string_response(timber);
        assert!(v.prepare_profile(1761));
        v.reset();
        let mut y = Vec::new();
        for (k, vel, ped) in [(68, 76, 127), (60, 110, 127), (68, 33, 90), (71, 95, 0)] {
            v.control(64, ped);
            assert!(v.score_on(k, vel));
            y.extend(block(&mut v, 11100, size));
            v.score_release(k, 60);
            y.extend(block(&mut v, 5400, size));
        }
        v.reset();
        assert_eq!(energy(&block(&mut v, 4000, size)), 0.);
        y
    };
    for timber in [false, true] {
        let a = play(timber, 32);
        let b = play(timber, 17);
        let peak = a
            .iter()
            .flatten()
            .zip(b.iter().flatten())
            .map(|(x, y)| (x - y).abs())
            .fold(0_f32, f32::max);
        assert!(peak < 1e-5, "block discrepancy {peak}");
        assert!(energy(&a) > 1e-12);
    }
}
#[test]
fn classic_pair_survives_body_change() {
    let mut new = player(48000, 1);
    new.string_response(true);
    assert!(new.prepare_profile(1761));
    new.reset();
    assert!(new.score_on(68, 88));
    block(&mut new, 12000, 32);
    new.resonant_response(false);
    assert!(new.prepare_profile(1761));
    new.reset();
    let mut old = player(48000, 1);
    for k in [48, 57, 68, 71] {
        assert!(old.score_on(k, 93) && new.score_on(k, 93));
    }
    assert!(block(&mut old, 18000, 32) == block(&mut new, 18000, 32));
}

#[test]
fn bridge_is_chunk_independent_and_resets() {
    let play = |field, size| {
        let mut v = player(48000, 1);
        v.bridge_response(field);
        assert!(v.prepare_profile(1761));
        v.reset();
        let mut y = Vec::new();
        for (k, vel, ped) in [(68, 76, 127), (60, 110, 127), (68, 33, 90), (71, 95, 0)] {
            v.control(64, ped);
            assert!(v.score_on(k, vel));
            y.extend(block(&mut v, 11100, size));
            v.score_release(k, 60);
            y.extend(block(&mut v, 5400, size));
        }
        v.reset();
        assert_eq!(energy(&block(&mut v, 4000, size)), 0.);
        y
    };
    for field in [false, true] {
        let a = play(field, 32);
        let b = play(field, 17);
        let peak = a
            .iter()
            .flatten()
            .zip(b.iter().flatten())
            .map(|(x, y)| (x - y).abs())
            .fold(0_f32, f32::max);
        assert!(peak < 1e-5, "block discrepancy {peak}");
        assert!(energy(&a) > 1e-12);
    }
}

#[test]
fn bridge_reset_drops_other_strings_last_pickup() {
    for field in [false, true] {
        let mut p = player(48000, 1);
        p.bridge_response(field);
        assert!(p.prepare_profile(1761));
        let mut play = |key| {
            p.reset();
            p.control(64, 127);
            let mut y = block(&mut p, 480, 32);
            assert!(p.score_on(key, 127));
            y.extend(block(&mut p, 12000, 32));
            p.score_release(key, 64);
            y.extend(block(&mut p, 11520, 32));
            y
        };
        let a = play(68);
        let _ = play(56);
        let b = play(68);
        let peak = a
            .iter()
            .flatten()
            .zip(b.iter().flatten())
            .map(|(x, y)| (x - y).abs())
            .fold(0_f32, f32::max);
        assert!(peak < 1e-7, "reset error {peak}");
    }
}
