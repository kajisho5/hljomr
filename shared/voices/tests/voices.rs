use hljomr_voices::BANK;
use std::collections::BTreeSet;

#[test]
fn registry_and_controls() {
    assert_eq!(BANK.len(), 98);
    let mut ids = BTreeSet::new();
    for i in BANK {
        assert!(ids.insert(i.code()));
        for (r, m, t) in [
            (0, 60, 1.),
            (48000, 0, 0.5),
            (44100, 96, f64::NAN),
            (44100, 60, 1.1),
        ] {
            assert!(i.start(r, m, t).is_err());
        }
        let mut silent = i.start(48000, i.midi(), 0.).unwrap();
        let mut a = [1.; 1024];
        silent.render(&mut a);
        assert!(a.iter().all(|&x| x == 0.));
    }
}

#[test]
fn attacks_and_releases_are_block_independent() {
    for i in BANK {
        let mut a = i.start(48000, i.midi(), 0.72).unwrap();
        let mut b = i.start(48000, i.midi(), 0.72).unwrap();
        let mut x = vec![0.; 12971];
        let mut y = x.clone();
        for on in [true, false] {
            if !on {
                a.release();
                b.release();
                b.release();
            }
            a.render(&mut x);
            for block in y.chunks_mut(127) {
                b.render(block);
            }
            assert!(x == y, "{}", i.name);
            if on {
                assert!(x.iter().any(|v| v.abs() > 0.005), "{}", i.name);
            }
        }
    }
}

#[test]
fn separate_air_jet_and_reed_colours_at_the_same_pitch() {
    let pair = |a: &str, b: &str, note: u8| {
        let sample = |name: &str| {
            let i = BANK.iter().find(|i| i.name == name).unwrap();
            let mut x = vec![0f32; 48000];
            i.start(48000, note, 0.72).unwrap().render(&mut x);
            x
        };
        let x = sample(a);
        let y = sample(b);
        let dot = |a: &[f32], b: &[f32]| {
            a.iter()
                .zip(b)
                .map(|(&v, &w)| f64::from(v) * f64::from(w))
                .sum::<f64>()
        };
        let similarity = dot(&x, &y).abs() / (dot(&x, &x) * dot(&y, &y)).sqrt();
        assert!(similarity < 0.98, "{a}/{b}: {similarity}");
    };
    pair("alto-flute", "shakuhachi", 62);
    pair("recorder", "eb-clarinet", 74);
}

#[test]
fn full_touch_near_reference_and_common_pitch() {
    let mut failures = Vec::new();
    for i in BANK {
        for midi in [i.midi() - 5, i.midi(), i.midi() + 5, 60] {
            let mut v = i.start(48000, midi, 1.).unwrap();
            let mut x = vec![0.; 24000];
            v.render(&mut x);
            assert!(x.iter().all(|y| y.is_finite()));
            let peak = x.iter().fold(0.0_f32, |a, b| a.max(b.abs()));
            if !(0.0001..1.).contains(&peak) {
                failures.push((i.name, midi, peak));
            }
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}

#[test]
fn common_octaves_full_touch_fit_the_output_range() {
    let mut excess = vec![];
    for i in BANK {
        for midi in (24..=96).step_by(12) {
            let mut voice = i.start(48000, midi, 1.).unwrap();
            let mut peak = 0f64;
            for k in 0..96000 {
                if k == 48000 {
                    voice.release();
                }
                let x = voice.raw_sample();
                assert!(x.is_finite());
                peak = peak.max(x.abs());
            }
            if peak >= 1. {
                excess.push((i.code(), midi, peak));
            }
        }
    }
    assert!(excess.is_empty(), "{excess:?}");
}

#[test]
fn independent_attacks_and_pauses() {
    for i in BANK {
        let make = || i.start(48000, i.midi(), 0.73).unwrap();
        let mut a = make();
        let mut b = make();
        let mut x = [0.; 4096];
        let mut y = [0.; 4096];
        a.render(&mut x);
        b.render(&mut y);
        assert!(x == y);
        assert!(a.damp(f64::NAN).is_err());
        assert!(a.effort(f64::INFINITY).is_err());
        let continuous = a.effort(0.).is_ok();
        if continuous {
            assert!(a.damp(0.5).is_err());
            a.render(&mut x);
            assert!(x[..512].iter().any(|v| *v != 0.), "{}", i.name);
            a.effort(0.83).unwrap();
            a.render(&mut x);
            assert!(x.iter().any(|v| v.abs() > 1e-5), "{}", i.name);
            a.release();
            assert!(a.effort(0.4).is_err());
        } else {
            a.damp(1.).unwrap();
            for _ in 0..2 {
                a.render(&mut x);
                b.render(&mut y);
            }
            let power = |v: &[f32]| v.iter().map(|v| v * v).sum::<f32>();
            assert!(power(&x) < power(&y), "{}", i.name);
        }
    }
}

#[test]
fn attack_variation_is_repeatable() {
    let flute = BANK.iter().find(|i| i.code() == "FLT").unwrap();
    let sample = |seed| {
        let mut v = flute.start(48000, 72, 0.75).unwrap();
        v.variation(seed).unwrap();
        let mut x = [0.; 4096];
        v.render(&mut x);
        assert!(v.variation(42).is_err());
        x
    };
    assert!(sample(0) != sample(1));
    assert!(sample(1) == sample(1));
}
