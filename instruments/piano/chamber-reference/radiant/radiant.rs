// Offline instrument. Only the discrete contact / work balance equations and
// wire scale of chamber-reference are shared; no sampled attack or room IR.
use std::fs::File;

fn instrument(key: u8, sr: u32, case: &str, stem: &str) -> Rig {
    let has = |x: &str| case.split('+').any(|t| t == x);
    let dt = 1. / sr as f64;
    let p = Piano::new(key, 76, sr, Trial::Full);
    let mut board = vec![];
    let mut response = [[0.; 3]; 3];
    let mut dump = BufWriter::new(File::create(format!("{stem}.plate")).unwrap());
    let (w, h, rho) = (1.46, 1.12, 5.9);
    let mass = w * h * rho / 4.;
    let k = key as f64 - 60.;
    let (bx, by) = (0.68 + 0.013 * k, 0.61 - 0.009 * k);
    let loading = if has("mid") {
        0.51
    } else if has("light") {
        0.44
    } else if has("low") {
        0.27
    } else {
        0.72
    };
    for i in 1..=64 {
        for j in 1..=64 {
            let x = PI * i as f64 / w;
            let y = PI * j as f64 / h;
            let freq = ((TAU * 69.).powi(2)
                + (1580. * x.powi(4) + 2. * 730. * x * x * y * y + 470. * y.powi(4)) / rho)
                .sqrt()
                / TAU;
            if freq > 12000. {
                continue;
            }
            let sigma = 7. + 0.029 * freq;
            let (sx, cx) = (x * bx).sin_cos();
            let (sy, cy) = (y * by).sin_cos();
            let width = if has("beam") {
                2.45
            } else if has("rail") {
                3.35
            } else {
                1.
            };
            let weight = loading
                * (-0.5 * width * width * ((0.016 * x).powi(2) + (0.009 * y).powi(2))).exp();
            // Normal, in-plane via bridge height, and rotation scaled to a wire offset.
            let g = [
                weight * sx * sy,
                weight * (0.12 * sx * sy + 0.009 * y * cy * sx),
                weight * 0.0035 * x * cx * sy,
            ];
            let bed_shape = (x * bx).sin()
                * (y * 0.083).sin()
                * (-0.5 * ((0.047 * x).powi(2) + (0.032 * y).powi(2))).exp();
            let m = Mode::new(dt, freq, mass, sigma, 0., bed_shape, g[0]);
            outer(&mut response, g, 0.5 * m.r);
            board.push((m, g));
            writeln!(
                dump,
                "{w} {h} {i} {j} {freq} {mass} {sigma} {} {} {} {bed_shape}",
                g[0], g[1], g[2]
            )
            .unwrap();
        }
    }
    let mut strings = vec![];
    let mut stat = [[0.; 3]; 3];
    let mut cross = [[0.; 3]; 3];
    let mut local = [0.; 3];
    let mut gaps = [0.; 3];
    let mut felt = p.felt;
    if has("soft") {
        felt.k *= 0.48
    }
    if has("hard") {
        felt.k *= 2.5
    }
    if has("deep") {
        felt.k *= 0.105;
    }
    if has("yield") {
        felt.k *= 0.035;
    }
    if has("pad") {
        felt.k *= 0.064;
    }
    if has("plush") {
        felt.k *= 0.045;
    }
    let factor = (p.f0 * 0.00038).min(0.235);
    for i in 0..3 {
        let side = i as f64 - 1.;
        let asym = has("wire");
        let d = if asym {
            [0.999, 1.0014, 1.][i]
        } else {
            1.0_f64
        };
        let mu = d * d;
        let ei = mu * mu;
        let spread = if asym { [-1.23, 0.31, 0.92][i] } else { side };
        let detune = (if has("stretch") { 0.00057 * p.f0 } else { 0. })
            + factor * spread * if has("wide") { 1.65 } else { 1. };
        let tension = (1. + detune / p.f0).powi(2) * mu * (1. + p.rigidity) - ei * p.rigidity;
        let distinct = has("seat");
        gaps[i] = if distinct { [44e-6, 0., 18e-6][i] } else { 0. };
        let angle = 0.075 + side * 0.025;
        let strike = if has("narrow") {
            0.131 + side * 0.0017
        } else if distinct {
            0.116 + side * 0.0017
        } else {
            0.125
        };
        for axis in 0..2 {
            let arm = if axis == 0 {
                [1., 0., side]
            } else {
                [0., 1., -1.]
            };
            let mut modes = vec![];
            for (j, old) in p.strings[1].modes.iter().step_by(2).enumerate() {
                let n = (j + 1) as f64;
                let freq = p.f0
                    * n
                    * ((tension + ei * p.rigidity * n * n) / (mu * (1. + p.rigidity))).sqrt()
                    + axis as f64 * n * (0.17 + 0.00047 * p.f0);
                if freq > 15000. {
                    break;
                }
                let hit = (n * PI * strike).sin()
                    * (-0.5 * (n * PI * 0.006 * p.f0 / 415.).powi(2)).exp()
                    * if axis == 0 { angle.cos() } else { angle.sin() };
                let port = old.port * tension;
                let sigma = (if has("trim") {
                    0.05 + 0.00008 * freq
                } else if has("loss") {
                    0.23 + 0.00055 * freq
                } else {
                    0.
                }) + (0.20 + 0.00032 * freq + 3.4e-8 * freq * freq + 0.0007 * n * n)
                    * if axis == 0 { 1. } else { 0.7 };
                let m = Mode::new(dt, freq, old.m * mu, sigma, port, hit, 0.);
                outer(&mut stat, arm, port * port * (1. / m.k - 0.5 * m.r));
                inc(&mut cross[i], arm, port * hit * m.r);
                local[i] += hit * hit * m.r;
                modes.push(m);
            }
            strings.push(Bank {
                modes,
                arm,
                contact: i,
                heat: 0.,
                drive: 0.,
                export: 0.,
            });
        }
    }
    // Open neighbouring unisons reduced to one vertical common mode per
    // partial. Shared bridge approximation, zero hammer contact.
    if has("choir") {
        for offset in [-24, -19, -12, -7, -5, -1, 1, 5, 7, 12, 19, 24] {
            let other = (key as i32 + offset) as u8;
            let note = Piano::new(other, 76, sr, Trial::Full);
            let arm = [0.48 * (-0.035 * (offset as f64).abs()).exp(), 0., 0.];
            let mut modes = vec![];
            for old in note.strings[0].modes.iter().step_by(2).take(12) {
                let f = (old.k / old.m).sqrt() / TAU;
                let m = Mode::new(dt, f, old.m, old.drag * dt / (2. * old.m), old.port, 0., 0.);
                outer(&mut stat, arm, m.port * m.port * (1. / m.k - 0.5 * m.r));
                modes.push(m);
            }
            strings.push(Bank {
                modes,
                arm,
                contact: 0,
                heat: 0.,
                drive: 0.,
                export: 0.,
            });
        }
    }
    let inv = inverse(from_fn(|i| {
        let mut row = mul(stat, response[i]);
        row[i] += 1.;
        row
    }));
    let comp = from_fn(|i| {
        from_fn(|j| {
            dt * dt / (2. * p.mh)
                + 0.5 * dot(cross[i], mul(inv, mul(response, cross[j])))
                + if i == j { local[i] } else { 0. }
        })
    });
    Rig {
        board,
        strings,
        stat,
        response,
        inv,
        comp,
        cross,
        dt,
        felt,
        gaps,
        mass: p.mh,
        resistance: 0.,
        bridge: [0.; 3],
        hammer: -0.01,
        vh: 0.,
        loss: 0.,
        board_heat: 0.,
        transfer: [0.; 3],
        peak: 0.,
        contact: 0.,
        force: [0.; 3],
        load: [0.; 3],
        bed: 0.,
        external: 0.,
    }
}

fn main() {
    let argv: Vec<_> = std::env::args().collect();
    let stem = &argv[1];
    let sr: u32 = argv[2].parse().unwrap();
    let key: u8 = argv[3].parse().unwrap();
    assert!((55..=73).contains(&key) && [48000, 96000, 192000].contains(&sr));
    let seq = argv[4].as_str();
    let mut rig = instrument(key, sr, &argv[5], stem);
    let (vel, mut spacing, pedal, gate, length) = match seq {
        "Repeat" => (vec![76; 9], 251, 127, 120, 4000),
        "Touch" => (
            vec![115, 38, 38, 38, 76, 115, 38, 38, 38],
            330,
            64,
            120,
            4000,
        ),
        "Tap" => (vec![76], 251, 127, 120, 4000),
        _ => (vec![seq.parse::<u8>().unwrap()], 6000, 0, 5000, 6000),
    };
    if seq == "Repeat" && argv.len() > 6 {
        spacing = argv[6].parse().unwrap();
        assert!((150..=350).contains(&spacing));
    }
    let ms = sr / 1000;
    let mut output = BufWriter::new(File::create(format!("{stem}.bin")).unwrap());
    let mut log = BufWriter::new(File::create(format!("{stem}.audit")).unwrap());
    let mut budget = 0.;
    let mut strikes = 0;
    let mut close = 0.;
    let mut lifted = 0;
    let mut max_err = 0.0_f64;
    let mut force = [0.0_f64; 3];
    let mut first = [0; 3];
    let mut n0 = 0;
    let action = argv[5].split('+').any(|t| t == "return");
    let mut catch = 0.;
    let bed = argv[5].split('+').any(|t| t == "bed");
    let mut impulse = 0.;
    for t in 0..length * ms {
        if strikes < vel.len() && t == (150 + spacing * strikes as u32) * ms {
            assert!(rig.compress().iter().all(|d| *d <= 0.));
            let vv = vel[strikes];
            let v = Piano::new(key, vv, sr, Trial::Full).speed;
            budget += 0.5 * rig.mass * (v * v - rig.vh * rig.vh);
            // Exploratory escapement distance with memory of rebound.
            // Passive recovery, excited only by the preceding rebound velocity.
            rig.hammer = if action { -0.0025 + catch } else { -0.0015 };
            assert!(rig.compress().iter().all(|d| *d <= 0.));
            rig.vh = v;
            impulse = 0.11 * rig.mass * v;
            strikes += 1;
            lifted = t + gate * ms;
            n0 = t;
            first = [0; 3];
            force = [0.; 3];
            rig.contact = 0.;
        }
        let live = rig.vh != 0. && (rig.vh > 0. || rig.hammer > -0.005);
        // Prescribed key-stop impulse near the rim, smooth finite duration.
        let phase = ((t - n0) as f64 * rig.dt - 0.004) / 0.0018;
        rig.bed = if bed && phase > 0. && phase < 1. {
            -impulse * (1. - (TAU * phase).cos()) / 0.0018
        } else {
            0.
        };
        rig.advance(live);
        if action {
            if t == n0 + 15 * ms && strikes > 0 {
                catch = (-0.0012 * rig.vh).clamp(0., 0.0012);
            }
            if t >= lifted {
                catch *= (-rig.dt / 0.125).exp();
            }
        }
        if live {
            for i in 0..3 {
                if rig.force[i] > 0. && first[i] == 0 {
                    first[i] = t - n0;
                }
                force[i] = force[i].max(rig.force[i]);
            }
        }
        if t == n0 + 15 * ms && strikes > 0 {
            writeln!(log, "{strikes} {:?} {:?} {}", first, force, rig.contact).unwrap();
            assert!(first.iter().all(|x| *x > 0));
        }
        let target = if t < lifted {
            0.
        } else if t < 3220 * ms {
            (1. - pedal as f64 / 127.).powi(2)
        } else {
            1.
        };
        close += (target - close) * (1. - (-rig.dt / 0.014).exp());
        if close > 1e-10 {
            let decay = (-2. * rig.dt * 32. * close).exp();
            for bank in rig.strings.iter_mut().take(6) {
                for m in &mut bank.modes {
                    bank.heat += 0.5 * m.m * m.v * m.v * (1. - decay * decay);
                    m.v *= decay;
                }
            }
        }
        for a in [
            rig.load[0],
            rig.load[1],
            rig.load[2],
            rig.bridge[0],
            rig.bed,
        ] {
            assert!(a.is_finite());
            output.write_all(&(a as f32).to_le_bytes()).unwrap();
        }
        if (t % ms == 0 || t + 1 == length * ms) && budget > 0. {
            let (e, heat, defect, _) = rig.audit();
            max_err = max_err.max(((e + heat - budget - rig.external).abs() + defect) / budget);
            assert!(
                e.is_finite() && heat.is_finite() && max_err < 1e-6,
                "{t} {max_err}"
            );
        }
    }
    writeln!(
        log,
        "{} {budget} {max_err} {} {}",
        rig.board.len(),
        rig.board_heat,
        rig.external
    )
    .unwrap();
}
