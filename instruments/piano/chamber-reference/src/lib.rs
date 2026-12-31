//! EXP-PNO-1776. Passive modal piano, SI units. No dependencies or recorded excitation.
use std::f64::consts::PI;
pub mod trace;
const TAU: f64 = 2. * PI;
pub const KEYS: [u8; 16] = [
    33, 36, 48, 55, 57, 60, 65, 68, 69, 70, 71, 72, 73, 76, 84, 96,
];
type V = [f64; 3];
fn dot(a: V, b: V) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
#[derive(Clone, Copy, Default)]
struct Mode {
    q: f64,
    v: f64,
    m: f64,
    k: f64,
    r: f64,
    a: f64,
    b: f64,
    drag: f64,
    dx: f64,
    port: f64,
    x: f64,
    y: f64,
}
impl Mode {
    fn new(dt: f64, hz: f64, m: f64, sigma: f64, port: f64, x: f64, y: f64) -> Self {
        let w = TAU * hz;
        // Exact phase of the isolated lossless oscillator. Dissipation and
        // external work use the actual displacement across the time step.
        let h = 2. * (w * dt / 2.).tan() / w;
        let k = w * w * m;
        let drag = 2. * m * sigma / dt;
        let r = 1. / (2. * m / (h * h) + 0.5 * k + drag);
        Self {
            m,
            k,
            port,
            x,
            y,
            r,
            a: 2. * m / h * r,
            b: 2. / h,
            drag,
            ..Self::default()
        }
    }
    #[inline(always)]
    fn free(&mut self) {
        self.dx = self.a * self.v - self.r * self.k * self.q;
    }
    #[inline(always)]
    fn finish(&mut self, force: f64) -> f64 {
        self.dx += self.r * force;
        self.q += self.dx;
        self.v = self.b * self.dx - self.v;
        self.drag * self.dx * self.dx
    }
    fn energy(&self, bridge: f64) -> f64 {
        let z = self.q - self.port * bridge / self.k;
        0.5 * (self.m * self.v * self.v + self.k * z * z)
    }
}

#[derive(Clone, Copy)]
struct Felt {
    k: f64,
    alpha: f64,
}
impl Felt {
    // Hertz-like power 5/2, U = (2/7) k [delta]_+^(7/2).
    fn pot(&self, d: f64) -> f64 {
        let u = d.max(0.);
        (2. / 7.) * self.k * u * u * u * u.sqrt()
    }
    fn force(&self, d: f64, z: f64) -> f64 {
        if d.max(z) <= 0. {
            return 0.;
        }
        let dz = z - d;
        let a = if dz.abs() < 1e-6 * z.max(d) {
            let t = 0.5 * (d + z);
            self.k * t * t * t.sqrt()
        } else {
            (self.pot(z) - self.pot(d)) / dz
        };
        a * (1. + self.alpha * dz).max(0.)
    }
    // Positive diagonal derivative; compliance is diagonal plus two
    // positive semidefinite outer products. Only the contact is nonlinear.
    fn solve(&self, d: V, u: V, s: [V; 3]) -> V {
        if (0..3).all(|i| d[i].max(u[i]) <= 0.) {
            return [0.; 3];
        }
        let mut z = u;
        for _ in 0..24 {
            let f: V = std::array::from_fn(|i| self.force(d[i], z[i]));
            let mut e: V = std::array::from_fn(|i| z[i] - u[i] + dot(s[i], f));
            if e.iter().all(|v| v.abs() < 3e-16) {
                return f;
            }
            let df: V = std::array::from_fn(|i| {
                let h = 1e-10;
                (self.force(d[i], z[i] + h) - self.force(d[i], z[i] - h)) / (2. * h)
            });
            let mut a = s;
            for i in 0..3 {
                for j in 0..3 {
                    a[i][j] *= df[j]
                }
                a[i][i] += 1.;
            }
            for i in 0..3 {
                for j in i + 1..3 {
                    let r = a[j][i] / a[i][i];
                    for k in i + 1..3 {
                        a[j][k] -= r * a[i][k]
                    }
                    e[j] -= r * e[i];
                }
            }
            for i in (0..3).rev() {
                for j in i + 1..3 {
                    e[i] -= a[i][j] * e[j]
                }
                e[i] /= a[i][i];
                z[i] -= e[i];
            }
        }
        panic!("contact did not converge {d:?} {u:?}");
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Trial {
    Full,
    Initial,
    Dense,
    ReducedLoss,
    Lossless,
    NoSpread,
    Vertical,
    LightBoard,
    Softer,
}
struct StringModes {
    modes: Vec<Mode>,
    gap: f64,
}
pub struct Piano {
    strings: Vec<StringModes>,
    board: Vec<Mode>,
    felt: Felt,
    dt: f64,
    mh: f64,
    speed: f64,
    hammer: f64,
    vh: f64,
    rb: f64,
    den: f64,
    kstat: f64,
    cross: V,
    comp: [V; 3],
    pub e0: f64,
    pub loss: [f64; 3],
    pub worst: f64,
    pub gain: f64,
    pub peak_force: f64,
    pub contact: f64,
    pub f0: f64,
    pub rigidity: f64,
    pub max_cross: f64,
}
#[derive(Default, Clone, Copy)]
pub struct Out {
    pub l: f64,
    pub r: f64,
    pub f: f64,
    pub direct: f64,
}
impl Piano {
    pub fn new(key: u8, velocity: u8, sr: u32, trial: Trial) -> Self {
        assert!((21..=108).contains(&key) && (1..=127).contains(&velocity) && sr >= 44100);
        let dt = 1. / f64::from(sr);
        let a = f64::from(key);
        let f0 = 440. * 2f64.powf((a - 69.) / 12.);
        let ratio = (a - 21.) / 87.;
        let points: [(f64, f64, f64); 8] = [
            (21., 2.045, 1.32),
            (31., 1.74, 1.18),
            (40., 1.38, 1.09),
            (48., 1.12, 1.04),
            (60., 0.675, 0.98),
            (72., 0.352, 0.925),
            (96., 0.097, 0.82),
            (108., 0.051, 0.78),
        ];
        let pair = points.windows(2).find(|v| a <= v[1].0).unwrap();
        let ((l0, d0), (l1, d1)) = ((pair[0].1, pair[0].2), (pair[1].1, pair[1].2));
        let t = (a - pair[0].0) / (pair[1].0 - pair[0].0);
        let length = l0 * (l1 / l0).powf(t);
        let wire = (d0 + (d1 - d0) * t) * 0.001;
        let tension = if key < 49 {
            800.
        } else {
            (2. * length * f0).powi(2) * 7850. * PI * wire * wire / 4.
        };
        let rigidity = PI.powi(3) * 2e11 * wire.powi(4) / (64. * tension * length * length);
        let mass = tension / (8. * length * f0 * f0);
        let voices = if key < 31 {
            1
        } else if key < 49 {
            2
        } else {
            3
        };
        let mh = 0.0125 - 0.008 * ratio;
        let speed = 0.18 + 5.05 * (f64::from(velocity) / 127.).powf(1.55);
        let e0 = 0.5 * mh * speed * speed;
        let dissip = if trial == Trial::Lossless { 0. } else { 1. };
        let first = trial == Trial::Initial;
        let dense = trial == Trial::Dense;
        let force_scale = if trial == Trial::Softer { 0.56 } else { 1. };
        let felt = Felt {
            k: force_scale
                * (if first {
                    1.4e10 + 1.4e11 * ratio.powi(3)
                } else {
                    1.8e10 + 1.85e11 * ratio.powi(3)
                })
                / voices as f64,
            alpha: dissip * 0.16 / dt,
        };
        let mut strings = vec![];
        let mut kstat = 0.;
        let mut cross = [0.; 3];
        let mut compliance = [0.; 3];
        let mut board = Vec::new();
        let mut rb = 0.;
        // Deterministic synthetic plate spectrum, one driving point, two
        // spatial observations. No board mode acts as a one-way sound source.
        for j in 0..(if first { 92 } else { 151 }) {
            let i = j as f64;
            let f =
                79. + (if first {
                    23.2 * i + 0.016 * i.powi(3)
                } else {
                    12.2 * i + 0.0035 * i.powi(3)
                }) + 5.2 * (i * 2.07).sin();
            let sigma = ((if first {
                14. + 0.052 * f
            } else if dense {
                18. + 0.067 * f
            } else {
                27. + 0.09 * f
            }) + 7. * (0.37 * i).sin())
                * dissip;
            let m = if first {
                16. / (1. + (f / 730.).powf(0.88))
            } else if dense {
                39. / (1. + (f / 730.).powf(0.88))
            } else {
                57. / (1. + (f / 1050.).powf(0.78))
            };
            let phase = 1.37 * i + 0.001 * (a - 60.) * (i + 12.);
            let shape = (0.62 + 0.24 * (2.36 * i).cos()) * if j % 2 == 0 { 1. } else { -1. };
            let direct = shape * (0.9 * f / (f + 120.));
            let left = direct + 0.35 * phase.sin();
            let right = direct + 0.35 * (phase + 0.004 * f).sin();
            let b = Mode::new(dt, f, m, sigma, shape, left, right);
            rb += 0.5 * shape * shape * b.r;
            board.push(b);
        }
        for j in 0..voices {
            let side = j as f64 - (voices - 1) as f64 / 2.;
            let spread = if trial == Trial::NoSpread {
                0.
            } else {
                side * if first {
                    (0.00058 * f0).min(0.43)
                } else {
                    (0.00038 * f0).min(0.235)
                }
            };
            let mut modes = Vec::new();
            let frac = 0.125 - 0.050 * ((a - 66.).max(0.) / 42.).powi(2) + 0.00018 * side;
            for n in 1..=104 {
                let z = n as f64;
                let fn_ = (f0 + spread) * z * ((1. + rigidity * z * z) / (1. + rigidity)).sqrt();
                if fn_ > 15000. {
                    break;
                }
                let width = (0.004 - 0.002 * ratio) / length;
                let projection = (PI * z * frac).sin() * (-0.5 * (width * PI * z).powi(2)).exp();
                for p in 0..2 {
                    if p == 1 && trial == Trial::Vertical {
                        continue;
                    }
                    let f = if p == 0 {
                        fn_
                    } else {
                        fn_ + z * (0.17 + 0.00047 * f0)
                    };
                    let sigma = (0.34 + 0.0004 * f + 0.000000042 * f * f + 0.0009 * z * z)
                        * dissip
                        * if p == 0 { 1. } else { 0.68 };
                    let sigma = if trial == Trial::ReducedLoss && n >= 2 {
                        sigma * 0.60
                    } else {
                        sigma
                    };
                    let bridge = (if n % 2 == 0 { -1. } else { 1. }) * tension * PI * z / length
                        * if p == 0 { 1. } else { 0.16 + 0.025 * side };
                    let bridge = bridge * if trial == Trial::LightBoard { 0.52 } else { 1. };
                    let angle = 0.075 + 0.025 * side;
                    let hit = projection * if p == 0 { angle.cos() } else { angle.sin() };
                    let m = Mode::new(
                        dt,
                        f,
                        mass,
                        sigma,
                        bridge,
                        hit,
                        if p == 0 { 1. } else { 0. },
                    );
                    kstat += bridge * bridge * (1. / m.k - 0.5 * m.r);
                    cross[j] += bridge * hit * m.r;
                    compliance[j] += hit * hit * m.r;
                    modes.push(m);
                }
            }
            strings.push(StringModes {
                modes,
                gap: 6e-6 * (side + 0.3).powi(2),
            });
        }
        let den = 1. + rb * kstat;
        let comp = std::array::from_fn(|i| {
            std::array::from_fn(|j| {
                dt * dt / (2. * mh)
                    + 0.5 * rb * cross[i] * cross[j] / den
                    + if i == j { compliance[i] } else { 0. }
            })
        });
        Self {
            strings,
            board,
            felt,
            dt,
            mh,
            speed,
            hammer: 0.,
            vh: speed,
            rb,
            den,
            kstat,
            cross,
            comp,
            e0,
            loss: [0.; 3],
            worst: 0.,
            gain: 0.,
            peak_force: 0.,
            contact: 0.,
            f0,
            rigidity,
            max_cross: 0.,
        }
    }
    pub fn size(&self) -> (usize, usize) {
        (self.strings.len(), self.strings[0].modes.len())
    }
    pub fn energy(&self) -> [f64; 5] {
        let mut e = [0.; 5];
        e[0] = 0.5 * self.mh * self.vh * self.vh;
        let mut b = 0.;
        for m in &self.board {
            b += m.port * m.q;
            e[4] += m.energy(0.)
        }
        for s in &self.strings {
            let mut d = self.hammer - s.gap;
            for m in &s.modes {
                d -= m.x * m.q;
                e[if m.y == 1. { 2 } else { 3 }] += m.energy(b)
            }
            e[1] += self.felt.pot(d);
        }
        e
    }
    pub fn step(&mut self) -> Out {
        let mut free = 0.;
        let mut b0 = 0.;
        let mut d = [-1.; 3];
        let mut u = d;
        let live = self.hammer > -0.012;
        for m in &mut self.board {
            m.free();
            b0 += m.port * (m.q + 0.5 * m.dx)
        }
        for (i, s) in self.strings.iter_mut().enumerate() {
            let mut pos = self.hammer - s.gap;
            let mut vel = self.dt * self.vh;
            for m in &mut s.modes {
                m.free();
                free += m.port * (m.q + 0.5 * m.dx);
                if live {
                    pos -= m.x * m.q;
                    vel -= m.x * m.dx;
                }
            }
            if live {
                d[i] = pos;
                u[i] = pos + vel
            }
        }
        let mut out = Out::default();
        let mut force = [0.; 3];
        if live {
            for i in 0..self.strings.len() {
                u[i] -= self.cross[i] * (b0 + self.rb * free) / self.den
            }
            force = self.felt.solve(d, u, self.comp);
            free += 0.5 * dot(self.cross, force);
            out.f = force.iter().sum();
            let dh = self.dt * (self.vh - 0.5 * self.dt * out.f / self.mh);
            self.hammer += dh;
            self.vh -= self.dt * out.f / self.mh;
            self.peak_force = self.peak_force.max(out.f);
            if out.f > 0. {
                self.contact += self.dt;
            }
        }
        let pressure = (free - self.kstat * b0) / self.den;
        let b = b0 + self.rb * pressure;
        for m in &mut self.board {
            self.loss[2] += m.finish(m.port * pressure);
            out.l += m.x * m.dx;
            out.r += m.y * m.dx;
        }
        for (i, s) in self.strings.iter_mut().enumerate() {
            let mut z = self.hammer - s.gap;
            for m in &mut s.modes {
                self.loss[1] += m.finish(m.x * force[i] + m.port * b);
                if live {
                    z -= m.x * m.q
                }
                out.direct += m.x * m.dx;
            }
            if live {
                let dl = force[i] * (z - d[i]) - self.felt.pot(z) + self.felt.pot(d[i]);
                self.loss[0] += dl;
                self.gain = self.gain.max(-dl / self.e0);
            }
        }
        out.l /= self.dt;
        out.r /= self.dt;
        out.direct /= self.dt * self.strings.len() as f64;
        out
    }
    pub fn rebound(&self) -> f64 {
        self.vh / self.speed
    }
    pub fn audit(&mut self) -> [f64; 5] {
        let e = self.energy();
        let defect = (e.iter().sum::<f64>() + self.loss.iter().sum::<f64>()) / self.e0 - 1.;
        self.worst = self.worst.max(defect.abs());
        self.max_cross = self.max_cross.max(e[3] / self.e0);
        e
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn conservative_limit_and_damped_contact() {
        for trial in [Trial::Full, Trial::Lossless] {
            for key in [33, 68, 71, 96] {
                let mut p = Piano::new(key, 115, 48000, trial);
                let mut prior = p.e0;
                for _ in 0..6400 {
                    p.step();
                    let total = p.audit().iter().sum::<f64>();
                    assert!(total.is_finite() && total <= prior + 1e-10 * p.e0);
                    prior = total;
                }
                assert!(p.gain < 1e-10 && p.worst < 1e-8 && p.rebound() < 0.);
                assert!(p.peak_force > 0. && p.max_cross > 0.);
                if trial == Trial::Lossless {
                    assert!((prior / p.e0 - 1.).abs() < 1e-9);
                } else {
                    assert!(p.loss.iter().all(|x| *x > 0.));
                }
            }
        }
    }
    #[test]
    fn upper_rate_refinement() {
        let strike = |fs| {
            let mut p = Piano::new(68, 76, fs, Trial::Full);
            for _ in 0..fs / 100 {
                p.step();
            }
            p.peak_force
        };
        let reference = strike(384000);
        assert!((strike(192000) - reference).abs() < (strike(48000) - reference).abs());
    }
}
