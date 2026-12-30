#![cfg(feature = "live")]
use nocturne_physics::live::Live;

fn model(mask: u8) -> Live {
    let mut p = Live::new(48000, 2., 1.).unwrap();
    if mask == 16 {
        p.bridge_response(true)
    } else {
        p.history_response(mask)
    };
    assert!(p.prepare_profile(1761));
    p.reset();
    assert!(p.action(0., 0., 0.25));
    p
}

fn play(p: &mut Live, n: usize, block: usize) -> Vec<[f32; 3]> {
    let mut a = vec![[0.; 3]; n];
    for b in a.chunks_mut(block) {
        p.process(b);
    }
    assert!(a.iter().flatten().all(|x| x.is_finite()));
    a
}

fn diff(a: &[[f32; 3]], b: &[[f32; 3]]) -> f32 {
    a.iter()
        .flatten()
        .zip(b.iter().flatten())
        .map(|(x, y)| (x - y).abs())
        .fold(0., f32::max)
}

fn pair(p: &mut Live, block: usize) -> Vec<[f32; 3]> {
    assert!(p.score_on(68, 108));
    play(p, 5760, block);
    p.score_release(68, 64);
    play(p, 6240, block);
    assert!(p.score_on(68, 45));
    play(p, 7200, block)
}

#[test]
fn history_is_optional_and_resettable() {
    let legacy = pair(&mut model(16), 32);
    assert_eq!(diff(&legacy, &pair(&mut model(0), 32)), 0.);
    let mut p = model(15);
    let a = pair(&mut p, 32);
    assert!(diff(&legacy, &a) > 0.00001);
    p.reset();
    assert_eq!(diff(&a, &pair(&mut p, 32)), 0.);
}

#[test]
fn packed_release_matches_scalar() {
    fn run(block: usize) -> Vec<[f32; 3]> {
        let mut p = model(15);
        p.control(64, 127);
        play(&mut p, 7200, block);
        for n in 21..=108 {
            assert!(p.score_on(n, 50));
        }
        play(&mut p, 12000, block);
        for n in 21..=108 {
            p.score_release(n, 90);
        }
        play(&mut p, 8367, block);
        p.control(64, 0);
        play(&mut p, 8000, block)
    }
    let a = run(1);
    for n in [32, 128, 256] {
        assert!(diff(&a, &run(n)) < 0.000001);
    }
}

#[test]
fn raised_pedal_decouples_finger_speed() {
    fn run(mask: u8, speed: u8) -> Vec<[f32; 3]> {
        let mut p = model(mask);
        p.control(64, 127);
        assert!(p.score_on(55, 80));
        play(&mut p, 14400, 32);
        p.score_release(55, speed);
        play(&mut p, 9600, 32);
        p.control(64, 0);
        play(&mut p, 12000, 32)
    }
    let old = diff(&run(0, 0), &run(0, 127));
    assert!(old > 0.000001);
    assert!(diff(&run(8, 0), &run(8, 127)) < old * 0.02);
}

#[test]
fn reset_silent_unstruck_neighbour() {
    for mask in [15, 0, 1, 2, 4, 8] {
        let mut p = model(mask);
        let mut fresh = model(mask);
        p.control(64, 127);
        if mask == 15 {
            assert!(p.score_on(80, 115));
        } else {
            for k in 21..=108 {
                assert!(p.score_on(k, 115));
            }
        }
        play(&mut p, 10000, 128);
        p.reset();
        for q in [&mut p, &mut fresh] {
            q.control(64, 127);
            assert!(q.score_on(68, 76));
        }
        assert_eq!(
            diff(&play(&mut p, 12000, 128), &play(&mut fresh, 12000, 128)),
            0.,
            "mask={mask}"
        );
    }
}

#[test]
fn reset_after_each_key() {
    let mut fresh = model(15);
    fresh.control(64, 127);
    fresh.score_on(68, 76);
    let reference = play(&mut fresh, 5000, 128);
    for k in 21..=108 {
        let mut p = model(15);
        p.control(64, 127);
        p.score_on(k, 115);
        play(&mut p, 3000, 128);
        p.reset();
        p.control(64, 127);
        p.score_on(68, 76);
        let d = diff(&play(&mut p, 5000, 128), &reference);
        assert_eq!(d, 0., "previous key {k}");
    }
}
#[test]
fn duplex_packed_release_matches_scalar() {
    fn run(block: usize) -> Vec<[f32; 3]> {
        let mut p = model(31);
        p.control(64, 127);
        play(&mut p, 7200, block);
        for n in 21..=108 {
            assert!(p.score_on(n, 50));
        }
        let mut all = play(&mut p, 12000, block);
        for n in 21..=108 {
            p.score_release(n, 90);
        }
        all.extend(play(&mut p, 8367, block));
        p.control(64, 0);
        all.extend(play(&mut p, 8000, block));
        all
    }
    let a = run(1);
    for n in [32, 128, 256] {
        assert!(diff(&a, &run(n)) < 0.000001);
    }
}

#[test]
fn duplex_is_a_distinct_resettable_path() {
    let mut p = model(31);
    let x = pair(&mut p, 32);
    assert!(diff(&x, &pair(&mut model(15), 32)) > 1e-7);
    p.reset();
    assert_eq!(diff(&x, &pair(&mut p, 32)), 0.);
}

#[test]
fn duplex_reset_after_high_key() {
    let mut p = model(31);
    p.control(64, 127);
    assert!(p.score_on(80, 115));
    play(&mut p, 16000, 128);
    p.reset();
    let mut q = model(31);
    for engine in [&mut p, &mut q] {
        engine.control(64, 127);
        assert!(engine.score_on(68, 76));
    }
    assert_eq!(
        diff(&play(&mut p, 16000, 128), &play(&mut q, 16000, 128)),
        0.
    );
}
