#![cfg(feature = "live")]
use nocturne_physics::live::Live;
fn render(rate: u32, release: bool, touch: bool, pedal: bool, key: u8) -> Vec<[f32; 3]> {
    let mut p = Live::new(rate, 2., 1.).unwrap();
    p.study_response(release, touch, false);
    assert!(p.prepare_profile(1761));
    p.reset();
    assert!(p.action(0., 0., 0.25));
    if pedal {
        p.control(64, 127);
    }
    assert!(p.score_on(key, 76));
    let mut output = vec![[0.; 3]; rate as usize * 12 / 10];
    let (a, b) = output.split_at_mut(rate as usize * 55 / 100);
    for block in a.chunks_mut(32) {
        p.process(block);
    }
    p.score_release(key, 64);
    for block in b.chunks_mut(32) {
        p.process(block);
    }
    assert!(output.iter().flatten().all(|x| x.is_finite()));
    output
}
fn power(v: &[[f32; 3]]) -> f64 {
    v.iter()
        .map(|y| {
            let m = 0.84 * (y[0] + y[1]) + 0.86 * y[2];
            f64::from(m).powi(2)
        })
        .sum::<f64>()
        / v.len() as f64
}
#[test]
fn release_follows_the_pedal() {
    for sr in [44100, 48000, 96000] {
        let baseline = render(sr, false, false, false, 68);
        let release = render(sr, true, false, false, 68);
        let held = render(sr, true, false, true, 68);
        let start = sr as usize * 92 / 100;
        assert!(power(&release[start..]) < power(&baseline[start..]) * 0.04);
        assert!(power(&held[start..]) > power(&release[start..]) * 30.);
        assert!(power(&release[..start / 2]) > power(&baseline[..start / 2]) * 0.90);
        assert!(power(&release[..start / 2]) < power(&baseline[..start / 2]) * 1.10);
    }
}
#[test]
fn touch_preserves_audible_pedal_contrast() {
    for k in [57, 60, 65, 67, 68] {
        let a = render(48000, true, true, true, k);
        let b = render(48000, true, true, false, k);
        assert!(power(&a[44160..]) > power(&b[44160..]) * 10., "key {k}");
    }
}

#[test]
fn balance_rebuild_is_stable() {
    fn run(rebuild: bool) -> Vec<[f32; 3]> {
        let mut p = Live::new(48000, 2., 1.).unwrap();
        p.study_response(true, true, true);
        assert!(p.prepare_profile(1761));
        if rebuild {
            p.set_environment(20., 50., 0., 442).unwrap();
            p.set_environment(20., 50., 0., 440).unwrap();
        }
        p.reset();
        assert!(p.score_on(65, 76));
        let mut out = vec![[0.; 3]; 24000];
        for b in out.chunks_mut(32) {
            p.process(b);
        }
        out
    }
    let a = run(false);
    let b = run(true);
    let delta = a
        .iter()
        .flatten()
        .zip(b.iter().flatten())
        .map(|(x, y)| (x - y).abs())
        .fold(0f32, f32::max);
    assert!(delta < 1e-6, "rebuild error {delta}");
}

#[test]
fn switching_back_clears_previous_voicing() {
    fn run(reuse: bool) -> Vec<[f32; 3]> {
        let mut p = Live::new(48000, 2., 1.).unwrap();
        if reuse {
            p.study_response(true, true, true);
            assert!(p.prepare_profile(1761));
        }
        p.study_response(false, false, false);
        assert!(p.prepare_profile(1761));
        p.set_environment(20., 50., 0., 440).unwrap();
        p.reset();
        assert!(p.score_on(60, 115));
        let mut out = vec![[0.; 3]; 12000];
        for b in out.chunks_mut(32) {
            p.process(b);
        }
        out
    }
    let a = run(true);
    let b = run(false);
    let diff = a
        .iter()
        .flatten()
        .zip(b.iter().flatten())
        .map(|(x, y)| (x - y).abs())
        .fold(0f32, f32::max);
    assert!(diff < 1e-6, "error {diff}");
}

// Held-out regression checks. Use multiple sample rates and a non-aligned block length.
fn short_note(stage: bool, key: u8, sr: u32, pedal: u8) -> Vec<[f32; 3]> {
    let mut piano = Live::new(sr, 2., 1.).unwrap();
    if stage {
        piano.stage_response();
    } else {
        piano.study_response(true, true, true);
    }
    assert!(piano.prepare_profile(1761));
    piano.reset();
    assert!(piano.action(0., 0., 0.25));
    piano.control(64, pedal);
    assert!(piano.score_on(key, 76));
    let mut out = vec![[0.; 3]; sr as usize];
    let (attack, tail) = out.split_at_mut(120 * sr as usize / 1000);
    for x in attack.chunks_mut(29) {
        piano.process(x);
    }
    piano.score_release(key, 64);
    for x in tail.chunks_mut(29) {
        piano.process(x);
    }
    assert!(out.iter().flatten().all(|x| x.is_finite()));
    out
}

#[test]
fn stage_preserves_extremes_with_shared_resonances() {
    for k in [21, 85, 108] {
        let a = short_note(true, k, 48000, 0);
        let b = short_note(false, k, 48000, 0);
        let d: Vec<_> = a
            .iter()
            .zip(&b)
            .map(|(p, q)| [p[0] - q[0], p[1] - q[1], p[2] - q[2]])
            .collect();
        println!("key {k} energy ratio {}", power(&d) / power(&b));
        assert!(power(&d) < power(&b) * 1e-6, "changed key {k}");
    }
}

#[test]
fn stage_short_damper_does_not_mute_the_board() {
    for sr in [44100, 48000, 96000] {
        let a = short_note(true, 68, sr, 0);
        let b = short_note(false, 68, sr, 0);
        let c = short_note(true, 68, sr, 127);
        let n = sr as usize;
        let late = |x: &[[f32; 3]]| power(&x[n * 8 / 10..]);
        assert!(late(&a) > late(&b) * 2.);
        assert!(late(&a) < late(&c) * 0.01);
        let attack = |x: &[[f32; 3]]| power(&x[n / 50..n / 10]);
        assert!((0.8..1.2).contains(&(attack(&a) / attack(&b))));
    }
}
