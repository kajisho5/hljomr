//! EXP73–76,108. Simply supported grillage of Euler–Bernoulli elements.
//! Project each local stiffness into 36 sine trial functions. Translational
//! lumped mass, orthogonal on this uniform mesh. No external data or solver.
use std::f64::consts::PI;
const N: usize = 36;
type Matrix<const D: usize> = [[f64; D]; D];
fn shape<const D: usize>(i: usize, x: f64, y: f64, along: bool) -> [f64; 2] {
    let side = D.isqrt();
    assert_eq!(side * side, D);
    let a = PI * ((i % side + 1) as f64) / 1.45;
    let b = PI * ((i / side + 1) as f64) / 1.65;
    let (sx, cx) = (a * x).sin_cos();
    let (sy, cy) = (b * y).sin_cos();
    [sx * sy, if along { a * cx * sy } else { b * sx * cy }]
}
fn assemble<const D: usize>(n: usize, flags: u8) -> Matrix<D> {
    let mut matrix = [[0.; D]; D];
    let dx = 1.45 / n as f64;
    let dy = 1.65 / n as f64;
    let modal_mass = 1.45 * 1.65 * 0.009 * 435. / 4.;
    for along in [true, false] {
        let (l, width) = if along { (dx, dy) } else { (dy, dx) };
        let beam = [
            [12., 6., -12., 6.],
            [6., 4., -6., 2.],
            [-12., -6., 12., -6.],
            [6., 2., -6., 4.],
        ];
        for lane in 1..n {
            let modulus: f64 = if flags & 1 == 0 {
                5.8e9
            } else if along {
                10.8e9
            } else {
                0.84e9
            };
            let rib = if !along && flags & 2 != 0 && lane % (n / 6) == 0 {
                11e9 * 0.024 * 0.039f64.powi(3) / 12.
            } else {
                0.
            };
            let ei = modulus * width * 0.009f64.powi(3) / 12. + rib;
            for j in 0..n {
                let at = |k, i| {
                    if along {
                        shape::<D>(i, k as f64 * dx, lane as f64 * dy, true)
                    } else {
                        shape::<D>(i, lane as f64 * dx, k as f64 * dy, false)
                    }
                };
                let u: [[f64; 4]; D] = std::array::from_fn(|i| {
                    let [w, r] = at(j, i);
                    let [z, s] = at(j + 1, i);
                    [w, r * l, z, s * l]
                });
                for a in 0..D {
                    let v: [f64; 4] = beam.map(|r| (0..4).map(|p| u[a][p] * r[p]).sum::<f64>());
                    for b in 0..=a {
                        let flex = (0..4).map(|p| v[p] * u[b][p]).sum::<f64>() * ei / l.powi(3);
                        // Effective in-plane stiffness of a shallow preloaded arch.
                        let membrane = if flags & 4 != 0 {
                            width * 12000. / l * (u[a][0] - u[a][2]) * (u[b][0] - u[b][2])
                        } else {
                            0.
                        };
                        matrix[a][b] += (flex + membrane) / modal_mass;
                        matrix[b][a] = matrix[a][b];
                    }
                }
            }
        }
    }
    matrix
}
fn eigen<const D: usize>(mesh: usize, flags: u8) -> Vec<(f64, [f64; D])> {
    let mut a = assemble::<D>(mesh, flags);
    let original = a;
    let mut vecs = [[0.; D]; D];
    for i in 0..D {
        vecs[i][i] = 1.;
    }
    for _ in 0..40 {
        let mut peak = 0f64;
        for i in 0..D {
            for j in 0..i {
                let cross = a[i][j];
                if cross.abs() < 1e-9 {
                    continue;
                }
                peak = peak.max(cross.abs());
                let angle = (2. * cross).atan2(a[j][j] - a[i][i]) * 0.5;
                let (s, c) = angle.sin_cos();
                for row in &mut a {
                    (row[i], row[j]) = (c * row[i] - s * row[j], s * row[i] + c * row[j]);
                }
                for k in 0..D {
                    (a[i][k], a[j][k]) = (c * a[i][k] - s * a[j][k], s * a[i][k] + c * a[j][k]);
                    (vecs[i][k], vecs[j][k]) = (
                        c * vecs[i][k] - s * vecs[j][k],
                        s * vecs[i][k] + c * vecs[j][k],
                    );
                }
            }
        }
        if peak < 1e-7 {
            break;
        }
    }
    let mut modes = Vec::new();
    for (i, v) in vecs.iter().enumerate() {
        let lambda = a[i][i];
        assert!(lambda > 0.);
        for j in 0..D {
            let r = (0..D).map(|k| original[j][k] * v[k]).sum::<f64>() - lambda * v[j];
            assert!(r.abs() < 1e-7 * lambda);
        }
        modes.push((lambda.sqrt() / (2. * PI), *v));
    }
    modes.sort_by(|a, b| a.0.total_cmp(&b.0));
    modes
}

fn at<const D: usize>(v: &[f64; D], x: f64, y: f64) -> f64 {
    (0..D).map(|j| shape::<D>(j, x, y, true)[0] * v[j]).sum()
}

fn solve(mesh: usize, flags: u8) -> Vec<[f64; 4]> {
    eigen::<N>(mesh, flags)
        .iter()
        .map(|(hz, v)| [*hz, at(v, 0.37, 1.26), at(v, 0.83, 0.89), at(v, 1.19, 0.36)])
        .collect()
}

// Compare complex driving-point mobility. Ritz space and retained mode
// count are distinct. Each truncation uses the same 10 x 10 eigensystem.
fn reduction() {
    let modes = eigen::<100>(24, 7);
    println!("id,x,y,retained,last_hz,relative_error_40_300,relative_error_300_1200");
    for (i, (x, y)) in [
        (0.37, 1.26),
        (0.6, 1.1),
        (0.83, 0.89),
        (1., 0.62),
        (1.19, 0.36),
    ]
    .into_iter()
    .enumerate()
    {
        let weights: Vec<_> = modes
            .iter()
            .map(|(hz, v)| (*hz, at(v, x, y).powi(2)))
            .collect();
        for (j, n) in [9, 18, 24, 36, 64].into_iter().enumerate() {
            let error = |lo, hi| {
                let (mut loss, mut power) = (0., 0.);
                for f in lo..hi {
                    let f = f as f64;
                    let (mut re, mut im) = (0., 0.);
                    let (mut r, mut t) = (0., 0.);
                    for (idx, &(hz, w)) in weights.iter().enumerate() {
                        let a = hz * hz - f * f;
                        let b = hz * f * (0.013 + 0.000012 * hz);
                        let gain = f * w / (a * a + b * b);
                        re += a * gain;
                        im -= b * gain;
                        if idx + 1 == n {
                            r = re;
                            t = im;
                        }
                    }
                    loss += (re - r).powi(2) + (im - t).powi(2);
                    power += re * re + im * im;
                }
                (loss / power).sqrt()
            };
            println!(
                "{},{x},{y},{n},{:.4},{:.6},{:.6}",
                651 + 5 * i + j,
                weights[n - 1].0,
                error(40, 300),
                error(300, 1201)
            );
        }
    }
}
fn main() {
    if std::env::args().nth(1).as_deref() == Some("bridge64") {
        println!(
            "// Generated by physics/examples/grillage.rs bridge64, 10 x 10 Ritz basis.\n#[rustfmt::skip]\npub(super) const BRIDGE:[[f32;4];64]=["
        );
        for (hz, v) in eigen::<100>(24, 7).into_iter().take(64) {
            println!(
                "[{hz:.6},{:.6},{:.6},{:.6}],",
                at(&v, 0.37, 1.26),
                at(&v, 0.83, 0.89),
                at(&v, 1.19, 0.36)
            );
        }
        println!("];");
        return;
    }
    if std::env::args().nth(1).as_deref() == Some("reduction") {
        return reduction();
    }
    let report = std::env::args().nth(1).as_deref() == Some("report");
    if report {
        println!("flags,mode,hz12,hz24,bass,middle,treble");
    } else {
        println!(
            "// Generated by physics/examples/grillage.rs. Hz and signed bridge samples.\n#[rustfmt::skip]\npub(super) const MODES:[[[f32;4];36];8]=["
        );
    }
    for flags in 0..8 {
        let modes = solve(24, flags);
        let coarse = solve(12, flags);
        if !report {
            println!("[");
        }
        for (i, [hz, b, m, h]) in modes.into_iter().enumerate() {
            if report {
                println!(
                    "{flags},{},{:.5},{hz:.5},{b:.6},{m:.6},{h:.6}",
                    i + 1,
                    coarse[i][0]
                );
            } else {
                println!("[{hz:.5},{b:.6},{m:.6},{h:.6}],");
            }
        }
        if !report {
            println!("],");
        }
    }
    if !report {
        println!("];");
    }
}
