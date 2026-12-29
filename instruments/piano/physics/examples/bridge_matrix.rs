//! EXP1502–1503. Offline rectangular-plate reference. SI units, e^(i omega t).
//! Emit independent Ritz blocks for a generalized symmetric eigensolver.
#![forbid(unsafe_code)]
use nocturne_physics::live::Scale;
use std::f64::consts::{PI, TAU};
use std::io::{self, BufWriter, Write};

const A: f64 = 1.45;
const B: f64 = 1.65;
const H: f64 = 0.009;
const RHO: f64 = 435.;
const BAYS: usize = 11;
const LONG: f64 = 0.36;
const SHORT: f64 = 1.26;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Layout {
    Isotropic,
    Bare,
    Ribs,
    Bridges,
}

#[derive(Clone, Copy)]
struct Shape {
    i: usize,
    j: usize,
}

impl Shape {
    // Equally spaced ribs are orthogonal across these folded sine indices.
    fn block(self) -> usize {
        let k = self.i % (2 * BAYS);
        k.min(2 * BAYS - k)
    }
    fn wave(self) -> (f64, f64) {
        (PI * self.i as f64 / A, PI * self.j as f64 / B)
    }
    fn sample(self, key: u8) -> f64 {
        // Two straight support lines. Project 88 nominal string endpoints
        // onto the central 80% of each line. Not a measured scale drawing.
        let (t, y) = if key < 49 {
            (f64::from(key - 21) / 27., SHORT)
        } else {
            (f64::from(key - 49) / 59., LONG)
        };
        let (a, b) = self.wave();
        (a * A * (0.1 + 0.8 * t)).sin() * (b * y).sin()
    }
}

fn plate(s: Shape, isotropic: bool) -> (f64, f64) {
    let (a, b) = s.wave();
    let ex = 10.8e9;
    let nu = 0.30;
    let (ey, g) = if isotropic {
        (ex, ex / (2. * (1. + nu)))
    } else {
        (0.84e9, 0.65e9)
    };
    let d = H.powi(3) / (12. * (1. - nu * nu * ey / ex));
    let twist = nu * ey * d + 2. * g * H.powi(3) / 12.;
    let k = ex * d * a.powi(4) + 2. * twist * (a * b).powi(2) + ey * d * b.powi(4);
    (A * B * 0.25 * k, A * B * 0.25 * RHO * H)
}

fn element(s: Shape, t: Shape, layout: Layout) -> (f64, f64) {
    let (mut k, mut m) = if s.i == t.i && s.j == t.j {
        plate(s, layout == Layout::Isotropic)
    } else {
        (0., 0.)
    };
    let (a, b) = s.wave();
    if matches!(layout, Layout::Ribs | Layout::Bridges) && s.j == t.j && s.block() == t.block() {
        // Sum sin(i*pi*r/bays) sin(l*pi*r/bays), r=1..bays-1.
        let plus = usize::from(s.i % (2 * BAYS) == t.i % (2 * BAYS));
        let minus = usize::from((s.i + t.i) % (2 * BAYS) == 0);
        let weight = (plus as f64 - minus as f64) * BAYS as f64 * B / 4.;
        k += weight * 11e9 * 0.024 * 0.039f64.powi(3) / 12. * b.powi(4);
        m += weight * RHO * 0.024 * 0.039;
    }
    if layout == Layout::Bridges && s.i == t.i {
        let (_, d) = t.wave();
        let weight =
            A * 0.5 * ((b * LONG).sin() * (d * LONG).sin() + (b * SHORT).sin() * (d * SHORT).sin());
        k += weight * 12e9 * 0.030 * 0.032f64.powi(3) / 12. * a.powi(4);
        m += weight * 660. * 0.030 * 0.032;
    }
    (k, m)
}

fn emit(mut out: impl Write, n: usize, layout: Layout) -> io::Result<()> {
    for block in 0..=BAYS {
        let shapes: Vec<_> = (1..=n)
            .flat_map(|i| (1..=2 * n).map(move |j| Shape { i, j }))
            .filter(|s| s.block() == block)
            .collect();
        let count = shapes.len();
        out.write_all(&(count as u64).to_le_bytes())?;
        for (r, &s) in shapes.iter().enumerate() {
            for &t in &shapes[..=r] {
                let (k, m) = element(s, t, layout);
                out.write_all(&k.to_le_bytes())?;
                out.write_all(&m.to_le_bytes())?;
            }
            for key in 21..=108 {
                out.write_all(&s.sample(key).to_le_bytes())?;
            }
        }
    }
    out.flush()
}

type Mode = [f64; 89]; // Hz, then 88 mass-normalized bridge coordinates
const ETA: f64 = 0.015; // assumed viscous loss factor at each resonance

#[derive(Default, Clone, Copy)]
struct Mobility {
    re: f64,
    im: f64,
}

impl Mobility {
    // Fraction of incident wave power delivered at this termination.
    // Only for a common, coherent input of characteristic impedance z.
    fn delivered(self, z: f64) -> f64 {
        let u = z * self.re;
        let v = z * self.im;
        4. * u / ((1. + u).powi(2) + v * v)
    }
}

// EXP1503. Collapse only out-of-band poles. The residue matrix remains
// positive semidefinite because each outer product has a positive weight.
struct Band {
    omega: f64,
    compliance: Vec<f64>,
}
const BOUNDS: [f64; 5] = [10000., 12000., 16000., 24000., f64::INFINITY];
impl Band {
    fn new(rows: &[Mode]) -> Option<Self> {
        let mut compliance = vec![0.; 88 * 88];
        let (mut first, mut second) = (0., 0.);
        for row in rows {
            let scale = (TAU * row[0]).powi(-2);
            let shape = &row[1..];
            for (i, &p) in shape.iter().enumerate() {
                let v = scale * p;
                first += v * p;
                second += scale * v * p;
                for (elem, q) in compliance[i * 88..][..=i].iter_mut().zip(shape) {
                    *elem += v * q;
                }
            }
        }
        if second == 0. {
            return None;
        }
        Some(Self {
            omega: (first / second).sqrt(),
            compliance,
        })
    }

    fn bands(modes: &[Mode], start: usize) -> Vec<Self> {
        assert!(modes.windows(2).all(|r| r[0][0] <= r[1][0]));
        BOUNDS[start..]
            .windows(2)
            .filter_map(|cut| {
                let i = modes.partition_point(|r| r[0] <= cut[0]);
                let j = modes.partition_point(|r| r[0] <= cut[1]);
                Self::new(&modes[i..j])
            })
            .collect()
    }

    fn entry(&self, a: u8, b: u8) -> f64 {
        self.compliance[usize::from(a.max(b) - 21) * 88 + usize::from(a.min(b) - 21)]
    }
}

impl Mobility {
    fn add_pole(&mut self, w: f64, wm: f64, residue: f64) {
        let k = wm * wm - w * w;
        let d = ETA * wm * w;
        let weight = residue * w / (k * k + d * d);
        self.re += weight * d;
        self.im += weight * k;
    }
}

// Velocity at b per unit force at a. Same modal shapes in both directions.
fn response(modes: &[Mode], bands: &[Band], a: u8, b: u8, hz: f64) -> Mobility {
    let mut y = Mobility::default();
    let w = TAU * hz;
    for row in modes {
        y.add_pole(
            w,
            TAU * row[0],
            row[usize::from(a - 20)] * row[usize::from(b - 20)],
        );
    }
    for band in bands {
        y.add_pole(w, band.omega, band.entry(a, b) * band.omega.powi(2));
    }
    y
}

fn probe(cut: Option<usize>, sweep: bool) {
    let mut bytes = Vec::new();
    std::io::Read::read_to_end(&mut io::stdin().lock(), &mut bytes).unwrap();
    assert!(!bytes.is_empty() && bytes.len() % (89 * 8) == 0);
    let modes: Vec<Mode> = bytes
        .chunks_exact(89 * 8)
        .map(|chunk| {
            let row = std::array::from_fn(|i| {
                f64::from_le_bytes(chunk[8 * i..8 * i + 8].try_into().unwrap())
            });
            assert!(row[0] > 0. && row.iter().all(|x| x.is_finite()));
            row
        })
        .collect();
    let (modes, bands) = if let Some(start) = cut {
        (
            &modes[..modes.partition_point(|r| r[0] <= BOUNDS[start])],
            Band::bands(&modes, start),
        )
    } else {
        (&modes[..], Vec::new())
    };
    if sweep {
        println!("hz,re,im");
        for i in 0..=2048 {
            let hz = 20. * 500f64.powf(f64::from(i) / 2048.);
            let y = response(modes, &bands, 86, 86, hz);
            println!("{hz:.7},{:.9e},{:.9e}", y.re, y.im);
        }
        return;
    }
    println!("key,partial,hz,z,strings,re,im,power_one,power_together,next_re,cross_re,even,odd");
    for key in 21..=108 {
        let g = Scale::model(key);
        let f = 440. * 2f64.powf((f64::from(key) - 69.) / 12.);
        let mu = g.tension / (2. * g.length * f).powi(2);
        let z = (g.tension * mu).sqrt();
        let next = if key == 48 || key == 108 {
            key - 1
        } else {
            key + 1
        };
        for n in [1., 2.] {
            let hz = n
                * f
                * Scale::stretch(key)
                * ((1. + g.rigidity * n * n) / (1. + g.rigidity)).sqrt();
            let y = response(modes, &bands, key, key, hz);
            let other = response(modes, &bands, next, next, hz);
            let cross = response(modes, &bands, key, next, hz);
            assert_eq!(cross.re, response(modes, &bands, next, key, hz).re);
            assert!(cross.re.powi(2) <= y.re * other.re * (1. + 1e-12));
            let mean = (y.re + other.re) / 2.;
            println!(
                "{key},{n},{hz:.6},{z:.6},{},{:.9e},{:.9e},{:.9e},{:.9e},{:.9e},{:.9e},{:.9e},{:.9e}",
                g.strings,
                y.re,
                y.im,
                y.delivered(z),
                y.delivered(z * f64::from(g.strings)),
                other.re,
                cross.re,
                mean + cross.re,
                mean - cross.re
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn band_preserves_static_cross_compliance() {
        let mut rows = [[0.; 89]; 5];
        for (i, hz) in [10000., 11000., 12000., 15000., 31000.]
            .into_iter()
            .enumerate()
        {
            rows[i][0] = hz;
            rows[i][1] = 0.5 + i as f64;
            rows[i][2] = 1. - i as f64;
        }
        let bands = Band::bands(&rows, 0);
        assert_eq!(bands.len(), 3);
        for (a, b) in [(21, 21), (21, 22), (22, 21), (22, 22)] {
            let original = response(&rows, &[], a, b, 0.01);
            let reduced = response(&rows[..1], &bands, a, b, 0.01);
            assert!((original.im / reduced.im - 1.).abs() < 1e-11);
            let v = response(&rows[..1], &bands, a, b, 8800.);
            assert_eq!(v.re, response(&rows[..1], &bands, b, a, 8800.).re);
        }
        for hz in (1..10000).step_by(13) {
            let load = |a, b| response(&rows[..1], &bands, a, b, hz as f64).re;
            assert!(load(21, 22).powi(2) <= load(21, 21) * load(22, 22));
        }
    }

    #[test]
    fn isotropic_limit() {
        let s = Shape { i: 3, j: 7 };
        let (a, b) = s.wave();
        let (k, m) = element(s, s, Layout::Isotropic);
        let expected = (a * a + b * b) * (10.8e9 * H * H / (12. * RHO * (1. - 0.3 * 0.3))).sqrt();
        assert!(((k / m).sqrt() / expected - 1.).abs() < 1e-12);
    }

    #[test]
    fn block_reduction_matches_direct_rib_sum() {
        for i in 1..=50 {
            for j in 1..=50 {
                let s = Shape { i, j: 3 };
                let t = Shape { i: j, j: 3 };
                let (k, m) = element(s, t, Layout::Ribs);
                let (k0, m0) = element(s, t, Layout::Bare);
                let area: f64 = (1..BAYS)
                    .map(|a| {
                        let x = PI * a as f64 / BAYS as f64;
                        (i as f64 * x).sin() * (j as f64 * x).sin() * B / 2.
                    })
                    .sum();
                let ei = 11e9 * 0.024 * 0.039f64.powi(3) / 12.;
                assert!(((m - m0) / (RHO * 0.024 * 0.039) - area).abs() < 1e-10);
                assert!(((k - k0) / (ei * s.wave().1.powi(4)) - area).abs() < 1e-9);
                if s.block() != t.block() {
                    assert_eq!(element(s, t, Layout::Bridges), (0., 0.));
                }
            }
        }
    }

    #[test]
    fn reflected_power_and_opposing_forces() {
        let mut r = [0.; 89];
        r[0] = 930.;
        r[1] = 2.;
        r[2] = -2.;
        let y = response(&[r], &[], 21, 21, r[0]);
        assert!((y.re - 4. / (ETA * TAU * r[0])).abs() < 1e-12);
        assert_eq!(y.im, 0.);
        assert_eq!(y.re + response(&[r], &[], 21, 22, r[0]).re, 0.);
        assert!((y.delivered(1. / y.re) - 1.).abs() < 1e-12);
        for i in 1..=10000 {
            let y = response(&[r], &[], 21, 21, i as f64);
            let power = y.delivered(4.);
            let reflected = ((1. - 4. * y.re).powi(2) + (4. * y.im).powi(2))
                / ((1. + 4. * y.re).powi(2) + (4. * y.im).powi(2));
            assert!((0.0..=1.).contains(&power));
            assert!((power + reflected - 1.).abs() < 1e-12);
        }
    }
}

fn main() {
    let args: Vec<_> = std::env::args().collect();
    let sweep = args.get(2).is_some_and(|s| s == "sweep");
    let layout = match args.get(1).map(String::as_str) {
        Some("probe") => return probe(None, sweep),
        Some("grouped") => return probe(Some(0), sweep),
        Some("guard") => return probe(Some(1), sweep),
        Some("iso") => Layout::Isotropic,
        Some("bare") => Layout::Bare,
        Some("ribs") => Layout::Ribs,
        Some("full") => Layout::Bridges,
        _ => panic!(
            "bridge_matrix probe [sweep] | grouped [sweep] | guard [sweep] | <iso|bare|ribs|full> N"
        ),
    };
    let n: usize = args[2].parse().unwrap();
    assert!((BAYS..=120).contains(&n));
    emit(BufWriter::new(io::stdout().lock()), n, layout).unwrap();
}
