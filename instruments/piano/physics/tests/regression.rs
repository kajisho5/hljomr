use nocturne_physics::{Fixture, Frame, Piano};
fn take(p: &mut Piano, n: usize) -> Vec<Frame> {
    let mut b = vec![[0.; 8]; n];
    p.process(&mut b);
    assert!(b.iter().flatten().all(|x| x.is_finite()));
    b
}
fn audible(b: &[Frame]) -> bool {
    b.iter().any(|s| s[0].abs() > 1e-12)
}
#[test]
fn all_reference_partitions_and_reset() {
    for voices in [2, 4, 6] {
        for gap in [0, 80] {
            for pedal in [0, 1] {
                let data = std::fs::read(format!("fixtures/c{voices}_{gap}_{pedal}.bin")).unwrap();
                let fixture = Fixture::parse(&data).unwrap();
                let mut p = fixture.engine();
                let a = take(&mut p, fixture.frames);
                assert!(audible(&a));
                p.reset();
                assert_eq!(p.frame(), 0);
                let mut b = vec![[0.; 8]; fixture.frames];
                let mut i = 0;
                for n in [1, 31, 5, 32, 127, 512, 3, 63].into_iter().cycle() {
                    if i == b.len() {
                        break;
                    }
                    let j = (i + n).min(b.len());
                    p.process(&mut b[i..j]);
                    i = j;
                }
                assert!(
                    a.iter()
                        .flatten()
                        .zip(b.iter().flatten())
                        .all(|(x, y)| x.to_bits() == y.to_bits())
                );
                assert_eq!(p.frame(), 40800);
            }
        }
    }
}
#[test]
fn keyboard_edges_and_causality() {
    assert!(Piano::keyboard(32000).is_err());
    let mut p = Piano::keyboard(48000).unwrap();
    assert!(!p.note_on(109, 0.7) && !p.note_on(20, 0.5) && !p.note_on(60, f64::NAN));
    assert!(p.note_on(60, 0.6));
    assert!(!audible(&take(&mut p, 576)));
    assert!(audible(&take(&mut p, 512)));
    p.note_off(60);
    p.note_on(60, 0.6);
    assert!(audible(&take(&mut p, 576))); // prior vibration survives the next press
    p.reset();
    p.note_on(60, 0.6);
    take(&mut p, 200);
    p.note_off(60);
    assert!(!audible(&take(&mut p, 1024)));
    p.note_on(60, 0.);
    assert!(!audible(&take(&mut p, 1024)));
}
#[test]
fn pedals() {
    fn render(pedal: u8) -> Vec<Frame> {
        let mut p = Piano::keyboard(48000).unwrap();
        if pedal == 1 {
            p.sostenuto(true)
        }
        if pedal == 2 {
            p.soft(1.)
        }
        p.note_on(60, 0.6);
        if pedal == 3 {
            p.sostenuto(true)
        }
        if pedal == 4 {
            p.damper(1.)
        }
        take(&mut p, 2800);
        p.note_off(60);
        take(&mut p, 2900)
    }
    let dry = render(0);
    assert_eq!(dry, render(1));
    assert_ne!(dry, render(2));
    assert_ne!(dry, render(3));
    let wet = render(4);
    assert_eq!(wet.last().unwrap()[7], 1.);
    assert!(dry.iter().zip(wet).any(|(a, b)| a[0] != b[0]));
}
#[test]
fn whole_keyboard_and_reset() {
    for rate in [44100, 48000, 96000] {
        let mut p = Piano::keyboard(rate).unwrap();
        for key in 21..=108 {
            assert!(p.note_on(key, 0.65))
        }
        let b = take(&mut p, 6000);
        assert!(audible(&b));
        p.reset();
        assert!(!audible(&take(&mut p, 1800)));
    }
}

#[test]
fn clear_resonance_keeps_clock_pedal_and_pending_hammer() {
    for rate in [44100, 48000, 88200, 96000, 176400, 192000] {
        let mut p = Piano::keyboard(rate).unwrap();
        p.damper(1.);
        p.note_on(48, 0.7);
        assert!(audible(&take(&mut p, 5000)));
        p.note_off(48);
        p.note_on(67, 0.7);
        let before = take(&mut p, 80)[79][7];
        p.silence_resonance();
        assert_eq!(p.frame(), 5080);
        let gap = take(&mut p, 200);
        assert!(gap.iter().all(|f| f[0] == 0.));
        // At high rates the pedal is still moving after 5080 frames.
        let step = 1. / (rate as f64 * 0.045);
        assert!((gap[0][7] - (before + step).min(1.)).abs() < 1e-10);
        assert!(audible(&take(&mut p, 3000)));
    }
}

#[test]
fn velocity_extremes_and_partitioned_restrike() {
    for rate in [44100, 48000, 88200, 96000, 176400, 192000] {
        let mut p = Piano::keyboard(rate).unwrap();
        let n = rate as usize * 3 / 100;
        for key in [21, 108] {
            p.reset();
            assert!(p.note_on(key, 1. / 127.));
            let soft = take(&mut p, n);
            assert!(audible(&soft));
            assert!(p.note_on(key, 1.));
            let hard = take(&mut p, n);
            let energy = |b: &[Frame]| b.iter().map(|f| f[0] * f[0]).sum::<f64>();
            assert!(energy(&hard) > energy(&soft));
            // No prior velocity, panel or bridge history may leak through reset.
            p.reset();
            p.note_on(key, 1. / 127.);
            let mut split = take(&mut p, 17);
            split.extend(take(&mut p, n - 17));
            assert_eq!(soft, split);
            p.note_on(key, 1.);
            let mut split = take(&mut p, n / 2);
            split.extend(take(&mut p, n - n / 2));
            assert_eq!(hard, split);
        }
    }
}
