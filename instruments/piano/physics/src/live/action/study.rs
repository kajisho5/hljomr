//! Offline interventions. No generated samples leave the test.
use crate::live::{Live, Radiation, horizon::bit};

fn db(samples: &[Radiation]) -> f64 {
    let sum: f64 = samples
        .iter()
        .flatten()
        .map(|&v| f64::from(v).powi(2))
        .sum();
    assert!(sum > 0. && sum.is_finite());
    10. * (sum / (3 * samples.len()) as f64).log10()
}

// Estimate the energy of one fundamental only. Use centred velocity,
// not the backward difference, and the modal mass of the primary wire.
fn fundamental(p: &Live, i: usize) -> f64 {
    let b = &p.banks[i];
    let v = f64::from(b.delta[0] - 0.5 * b.spring[0] * b.x[0]) / p.dt;
    0.5 * p.piano.keys[i].string.mass * (v * v + (b.frequency[0] * f64::from(b.x[0])).powi(2))
}

fn probe(id: usize, key: u8, v: u8, phase: usize, mode: usize) {
    let mut p = Live::new(48000, 2., 1.).unwrap();
    let i = usize::from(key - 21);
    let setup = id <= 1550;
    let repeat = id <= 1570 && !setup;
    assert!(p.prepare_profile(if setup || (repeat && mode == 0) {
        1531
    } else {
        1750
    }));
    assert!(p.action(
        if !repeat && !setup && mode == 9 {
            -0.7
        } else {
            0.
        },
        0.,
        if !repeat && !setup && mode == 8 {
            0.
        } else {
            0.25
        }
    ));
    if setup {
        super::voice(
            &mut p.banks[i],
            key,
            (mode % 3) as f32 * 0.5,
            (mode / 3) as f32 * 0.5,
        );
    }
    let period = if repeat {
        8640 + (12000. * phase as f64 / (440. * 2f64.powf((f64::from(key) - 69.) / 12.))).round()
            as usize
    } else {
        5760
    };
    let mut out = vec![[0.; 3]; period];
    let mut first = 0.;
    let hits = if setup { 1 } else { 4 };
    for j in 0..hits {
        // Isolate the key-down correction, leaving unrelated flags untouched.
        let flags = p.field.flags;
        if !repeat && !setup && (1..=6).contains(&mode) {
            p.field.flags.0 &= !bit([0, 68, 69, 70, 71, 72, 101][mode]);
        }
        assert!(p.note_on(key, v));
        p.field.flags = flags;
        if repeat && mode > 0 && j > 0 {
            let w = p.piano.keys[i].string.pad[0] as f32;
            p.banks[i].overlap = match mode {
                1 => 0.,
                2 => 340. / w,
                3 => p.banks[i].overlap * (2. / 3.),
                _ => p.banks[i].overlap,
            };
        }
        if !repeat && !setup && mode == 7 {
            p.banks[i].overlap = 0.;
        }
        let k = &p.piano.keys[i];
        let input = 0.5 * k.hammer_mass * k.stroke.unwrap().hit.powi(2);
        p.process(&mut out[..576]);
        let before = fundamental(&p, i);
        p.process(&mut out[576..624]);
        let after = fundamental(&p, i);
        p.process(&mut out[624..3840]);
        p.note_off(key);
        p.process(&mut out[3840..]);
        let front = db(&out[..1680]);
        if j == 0 {
            first = front;
        }
        if j + 1 == hits {
            let body = db(&out[1920..5280]);
            println!(
                "path,{id},{key},{v},{mode},{period},{first:.6},{front:.6},{body:.6},{input:.7e},{before:.7e},{after:.7e}"
            );
        }
    }
}

#[test]
#[ignore = "offline EXP1533–1570 and 1651–1700"]
fn intervention_grid() {
    for (n, v) in [38, 72, 105].into_iter().enumerate() {
        for mode in 0..6 {
            for k in [87, 99] {
                probe(1533 + n * 6 + mode, k, v, 0, mode);
            }
        }
    }
    for phase in 0..4 {
        for mode in 0..5 {
            for k in [87, 99] {
                probe(1551 + 5 * phase + mode, k, 72, phase, mode);
            }
        }
    }
    for (n, k) in [48, 79, 85, 87, 99].into_iter().enumerate() {
        for mode in 0..10 {
            probe(1651 + 10 * n + mode, k, 105, 0, mode);
        }
    }
}

// Reduced, quasi-static energy budget, SI. The drive is work at the
// key front. Dimensions and coefficients are illustrative, not measured.
fn bench(id: usize, material: usize, rh: f64, side: f64, variant: usize, ms: f64) {
    let (density, young, top, clearance, friction): (f64, f64, f64, f64, f64) = match material {
        1 => (550., 12e9, 0.004, 0.0006, 0.16),
        2 => (430., 10e9, 0.007, 0.0006, 0.16),
        3 => (430., 10e9, 0.004, 0.0003, 0.16),
        4 => (430., 10e9, 0.004, 0.0006, 0.26),
        _ => (430., 10e9, 0.004, 0.0006, 0.16),
    };
    let front: f64 = 0.23;
    let rear: f64 = 0.22;
    let width: f64 = 0.022;
    let thick: f64 = 0.021;
    let force: f64 = 5.;
    let hammer: f64 = 0.007;
    let ratio: f64 = if variant == 1 { 5.45 } else { 5.1 };
    let wippen = if variant == 2 { 0.036 } else { 0.024 };
    let letoff = if variant == 3 { 0.003 } else { 0.002 };
    let shank = if variant == 4 { 0.09 } else { 0.045 };
    let check = if variant == 5 { 0.018 } else { 0.013 };
    let spring = if variant == 6 { 48. } else { 75. };
    let jack = if variant == 7 { 0.0025 } else { 0.0016 };
    let punching = if variant == 8 { 38000. } else { 22000. };
    let pivot = if variant == 9 { 0.003 } else { 0.0015 };
    // A lever reflected to its playing point, plus the hammer load.
    let inertia =
        density * width * thick * (front.powi(3) + rear.powi(3)) / 3. + top * 0.18f64.powi(2);
    let key_mass = inertia / front.powi(2);
    let load = key_mass + wippen + hammer * ratio.powi(2);
    let delta = rh - 50.;
    let gap = clearance - width * 0.00032 * delta;
    let pin = 0.00014 - 0.000002 * delta;
    // Unilateral guide and neighbour reactions at an imposed side offset.
    let neighbour = (side - gap).max(0.) * 2100.;
    let guide = (side - pin).max(0.) * 1400.;
    let drag = friction * (guide + neighbour) + pivot / front;
    let dip = (0.046 - letoff) / ratio;
    let bend = front.powi(3) * force / (3. * young * width * thick.powi(3) / 12.);
    let work = force * dip;
    let loss = drag * dip + 0.5 * force * bend + 0.45 * dip;
    let kinetic = work - loss;
    assert!(kinetic > 0.);
    let speed = (2. * kinetic / load).sqrt();
    let flight = 0.5 * hammer * (ratio * speed).powi(2);
    let delivered = flight * (1. - shank) - hammer * 9.81 * letoff;
    let bottom = 0.5 * key_mass * speed.powi(2) + (force - drag - 0.45) * (0.010 - dip);
    let crush = (2. * bottom / punching).sqrt();
    let check_time = check / ((2. * delivered / hammer).sqrt() * 0.3);
    // Release starts after 35 ms. The lever must lift the hammer
    // far enough for the jack to reset before the next strike.
    let elapsed = (ms * 0.001 - 0.035 - check_time).max(0.);
    let omega: f64 = (spring / hammer).sqrt();
    let lift = check * 0.5 * (1. - (elapsed * omega).min(std::f64::consts::PI).cos());
    let ready = lift >= jack;
    let launch = if ready {
        (2. * delivered / hammer).sqrt()
    } else {
        0.
    };
    let balance = work
        - loss
        - 0.5 * (key_mass + wippen) * speed.powi(2)
        - delivered
        - flight * shank
        - hammer * 9.81 * letoff;
    assert!(balance.abs() < 1e-12);
    println!(
        "bench,{id},{material},{rh},{side:.6},{variant},{ms},{gap:.7},{neighbour:.6},{drag:.6},{bend:.8},{crush:.8},{lift:.8},{launch:.7},{delivered:.8},{balance:.2e}"
    );
}

#[test]
fn passive_action_budget() {
    let mut id = 1571;
    for material in 0..5 {
        for rh in [30., 50., 70.] {
            for side in [0.0001, 0.0005] {
                bench(id, material, rh, side, 0, 180.);
                id += 1;
            }
        }
    }
    for variant in 0..10 {
        for ms in [50., 56., 58., 60., 100.] {
            bench(id, 0, 50., 0.0001, variant, ms);
            id += 1;
        }
    }
    assert_eq!(id, 1651);
}
