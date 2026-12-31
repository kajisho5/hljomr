// EXP-PNO-1795. Standalone diagnostic, built within the chamber-reference
// library scope by run.py so the production library and trace stay unchanged.
use std::io::{BufWriter, Write};
type Pair = [f64; 2];
type Mat = [Pair; 2];
fn mul(m: Mat, x: Pair) -> Pair {
    m.map(|v| v[0] * x[0] + v[1] * x[1])
}
fn sum(x: Pair, y: Pair) -> Pair {
    [x[0] + y[0], x[1] + y[1]]
}
fn outer(m: &mut Mat, r: f64, a: f64) {
    m[0][0] += r;
    m[0][1] += r * a;
    m[1][0] += r * a;
    m[1][1] += r * a * a;
}
fn port(x: Pair, a: f64) -> f64 {
    x[0] + a * x[1]
}
fn side(j: usize, n: usize) -> f64 {
    j as f64 - (n - 1) as f64 / 2.
}

struct PairBridge {
    base: Piano,
    slope: Vec<f64>,
    side: V,
    stat: Mat,
    adm: Mat,
    inv: Mat,
    b: Pair,
    heat: [f64; 3],
    drive: f64,
    worst: f64,
    growth: f64,
    prior: f64,
    last_force: V,
    reactions: Pair,
    jobs: [[[f64; 3]; 12]; 3],
    transfer: Pair,
}

impl PairBridge {
    fn new(k: u8, v: u8, sr: u32, case: &str) -> Self {
        let opts: Vec<_> = case.split('+').collect();
        let yes = |s| opts.contains(&s);
        for name in &opts {
            assert!(
                [
                    "full", "tight", "loose", "rigid", "tilt", "flat", "slope", "loss", "elastic",
                    "steep", "locked", "reverse"
                ]
                .contains(name)
                    || name.starts_with("splay=")
            );
        }
        let mut p = Piano::new(
            k,
            v,
            sr,
            if yes("elastic") {
                Trial::Lossless
            } else if yes("locked") {
                Trial::NoSpread
            } else {
                Trial::Full
            },
        );
        let mut r = [[0.; 2]; 2];
        let mut stat = [[0.; 2]; 2];
        let mut slope = Vec::new();
        let scale = if yes("steep") {
            0.22
        } else if yes("slope") {
            0.09
        } else {
            0.
        };
        for (j, b) in p.board.iter_mut().enumerate() {
            let hz = (b.k / b.m).sqrt() / TAU;
            let gradient = scale * (hz / 2000.).sqrt() * (j as f64 * 1.618 + 0.3).sin();
            slope.push(gradient);
            if yes("loss") {
                let sigma = 0.5 * b.drag * p.dt / b.m;
                let f = hz / 1400.;
                *b = Mode::new(
                    p.dt,
                    hz,
                    b.m,
                    sigma * (1. + 0.60 * f * f / (1. + f * f)),
                    b.port,
                    b.x,
                    b.y,
                );
            }
            outer(&mut r, 0.5 * b.port * b.port * b.r, gradient);
        }
        let n = p.strings.len();
        let xs: V = std::array::from_fn(|i| side(i, n));
        let mut cross = [0.; 3];
        let mut comp = [0.; 3];
        for (i, s) in p.strings.iter_mut().enumerate() {
            let a = xs[i];
            let angle0 = 0.075 + 0.025 * a;
            let angle = if yes("flat") {
                0.
            } else if yes("tilt") {
                angle0 + 0.055
            } else if yes("reverse") {
                angle0 - 0.055
            } else {
                angle0
            };
            // Signed fractional bending change per outer string; f1 stays fixed.
            let stiffness = opts
                .iter()
                .find_map(|opt| opt.strip_prefix("splay="))
                .map(|value| value.parse::<f64>().unwrap())
                .unwrap_or(if yes("rigid") { 0.03 } else { 0. });
            assert!(stiffness.abs() <= 0.08);
            let delta = stiffness * a;
            let d = if yes("tight") {
                0.5
            } else if yes("loose") {
                1.5
            } else {
                1.
            };
            for (j, m) in s.modes.iter_mut().enumerate() {
                let z = (j / 2 + 1) as f64;
                let q = if j % 2 == 0 {
                    angle.cos() / angle0.cos()
                } else {
                    angle.sin() / angle0.sin()
                };
                let bend = |b: f64| z * ((1. + b * z * z) / (1. + b)).sqrt();
                let spread = if yes("locked") {
                    0.
                } else {
                    a * (0.00038 * p.f0).min(0.235)
                };
                let hz0 = (m.k / m.m).sqrt() / TAU;
                let f = hz0 + (p.f0 + d * spread) * bend(p.rigidity * (1. + delta))
                    - (p.f0 + spread) * bend(p.rigidity);
                if d != 1. || delta != 0. || angle != angle0 {
                    *m = Mode::new(
                        p.dt,
                        f,
                        m.m,
                        0.5 * m.drag * p.dt / m.m,
                        m.port,
                        m.x * q,
                        m.y,
                    );
                }
                outer(&mut stat, m.port * m.port * (1. / m.k - 0.5 * m.r), a);
                cross[i] += m.port * m.x * m.r;
                comp[i] += m.x * m.x * m.r;
            }
        }
        let mut a = mul(r, stat[0]);
        let mut b = mul(r, stat[1]);
        a[0] += 1.;
        b[1] += 1.;
        let det = a[0] * b[1] - b[0] * a[1];
        assert!(det > 0.);
        let inv = [[b[1] / det, -b[0] / det], [-a[1] / det, a[0] / det]];
        p.cross = cross;
        p.comp = std::array::from_fn(|i| {
            std::array::from_fn(|j| {
                let coupling = port(mul(inv, mul(r, [1., xs[j]])), xs[i]);
                p.dt * p.dt / (2. * p.mh)
                    + 0.5 * cross[i] * cross[j] * coupling
                    + if i == j { comp[i] } else { 0. }
            })
        });
        let drive = p.e0;
        Self {
            base: p,
            slope,
            side: xs,
            stat,
            adm: r,
            inv,
            b: [0.; 2],
            heat: [0.; 3],
            drive,
            worst: 0.,
            growth: 0.,
            prior: drive,
            last_force: [0.; 3],
            reactions: [0.; 2],
            jobs: [[[0.; 3]; 12]; 3],
            transfer: [0.; 2],
        }
    }
    fn energy(&self) -> [f64; 5] {
        let p = &self.base;
        let mut e = [0.; 5];
        e[0] = 0.5 * p.mh * p.vh * p.vh;
        for b in &p.board {
            e[4] += b.energy(0.)
        }
        for (i, s) in p.strings.iter().enumerate() {
            let mut z = p.hammer - s.gap;
            for (j, m) in s.modes.iter().enumerate() {
                e[2 + j % 2] += m.energy(port(self.b, self.side[i]));
                z -= m.x * m.q;
            }
            e[1] += p.felt.pot(z);
        }
        e
    }
    fn audit(&mut self) {
        let total = self.energy().into_iter().sum::<f64>();
        let defect = ((total + self.heat.iter().sum::<f64>()) / self.drive - 1.).abs();
        assert!(defect < 1e-7);
        self.worst = self.worst.max(defect);
        self.growth = self.growth.max((total - self.prior) / self.drive);
        assert!(self.growth < 1e-7);
        self.prior = total;
    }
    fn launch(&mut self) {
        self.audit();
        let old = self.energy();
        assert!(old[1] == 0.);
        let p = &mut self.base;
        // The returned hammer is taken out. Incoming energy is supplied by
        // the player. Keep all residual string and soundboard states.
        p.hammer = -0.004;
        p.vh = p.speed;
        let net = p.e0 - old[0];
        self.drive += net;
        self.prior += net;
        assert!(self.energy()[1] == 0.);
    }
    // Reset selected energy coordinates at the start of a second launch.
    // Preserve all unselected strains relative to their current endpoint.
    fn remove_state(&mut self, mask: u8) -> f64 {
        assert!(mask <= 7);
        self.audit();
        let before = self.energy();
        assert_eq!(before[1], 0.);
        let old = self.b;
        if mask & 4 != 0 {
            for b in &mut self.base.board {
                b.q = 0.;
                b.v = 0.;
            }
            self.b = [0.; 2];
        }
        for (i, s) in self.base.strings.iter_mut().enumerate() {
            let b0 = port(old, self.side[i]);
            let b = port(self.b, self.side[i]);
            for (j, m) in s.modes.iter_mut().enumerate() {
                if mask & (1 << (j % 2)) != 0 {
                    m.q = m.port * b / m.k;
                    m.v = 0.;
                } else if mask & 4 != 0 {
                    m.q -= m.port * b0 / m.k;
                }
            }
        }
        let removed = (0..3)
            .filter(|j| mask & (1 << j) != 0)
            .map(|j| before[2 + j])
            .sum::<f64>();
        self.prior -= removed;
        self.drive -= removed;
        self.audit();
        removed
    }
    fn next(&mut self) -> [f64; 2] {
        let p = &mut self.base;
        let live = p.hammer > -0.012;
        let mut q0 = [0.; 2];
        for (j, b) in p.board.iter_mut().enumerate() {
            b.free();
            let t = b.port * (b.q + 0.5 * b.dx);
            q0 = sum(q0, [t, t * self.slope[j]]);
        }
        let mut f0 = [0.; 2];
        let mut d = [-1.; 3];
        let mut u = d;
        for (i, s) in p.strings.iter_mut().enumerate() {
            let mut z = p.hammer - s.gap;
            let mut v = p.dt * p.vh;
            let mut t = 0.;
            for m in &mut s.modes {
                m.free();
                t += m.port * (m.q + 0.5 * m.dx);
                if live {
                    z -= m.x * m.q;
                    v -= m.x * m.dx;
                }
            }
            f0 = sum(f0, [t, t * self.side[i]]);
            if live {
                d[i] = z;
                u[i] = z + v;
            }
        }
        let mut force = [0.; 3];
        if live {
            let b = mul(self.inv, sum(q0, mul(self.adm, f0)));
            for i in 0..p.strings.len() {
                u[i] -= p.cross[i] * port(b, self.side[i]);
            }
            force = p.felt.solve(d, u, p.comp);
            for i in 0..p.strings.len() {
                let f = 0.5 * force[i] * p.cross[i];
                f0 = sum(f0, [f, f * self.side[i]]);
            }
            let f = force.iter().sum::<f64>();
            p.hammer += p.dt * (p.vh - 0.5 * p.dt * f / p.mh);
            p.vh -= p.dt * f / p.mh;
            p.peak_force = p.peak_force.max(f);
            if f > 0. {
                p.contact += p.dt;
            }
        }
        self.last_force = force;
        let b = mul(self.inv, sum(q0, mul(self.adm, f0)));
        let k = mul(self.stat, b);
        self.reactions = [f0[0] - k[0], f0[1] - k[1]];
        let previous = self.b;
        let mut y = [0.; 2];
        self.b = [0.; 2];
        for (j, m) in p.board.iter_mut().enumerate() {
            self.heat[2] += m.finish(m.port * port(self.reactions, self.slope[j]));
            let t = m.port * m.q;
            self.b = sum(self.b, [t, t * self.slope[j]]);
            y[0] += m.x * m.dx;
            y[1] += m.y * m.dx;
        }
        for (i, s) in p.strings.iter_mut().enumerate() {
            let shift = port(b, self.side[i]);
            let db = port(self.b, self.side[i]) - port(previous, self.side[i]);
            let mut z = p.hammer - s.gap;
            for (j, m) in s.modes.iter_mut().enumerate() {
                let heat = m.finish(m.x * force[i] + m.port * shift);
                self.heat[1] += heat;
                if j < 12 {
                    let ledger = &mut self.jobs[i][j];
                    ledger[0] += heat;
                    ledger[1] += m.port * (m.q - 0.5 * m.dx - m.port * shift / m.k) * db;
                    ledger[2] += m.x * force[i] * m.dx;
                }
                if live {
                    z -= m.x * m.q;
                }
            }
            if live {
                let loss = force[i] * (z - d[i]) - p.felt.pot(z) + p.felt.pot(d[i]);
                self.heat[0] += loss;
                assert!(loss >= -1e-10 * p.e0);
            }
        }
        for j in 0..2 {
            self.transfer[j] += self.reactions[j] * (self.b[j] - previous[j]);
        }
        y.map(|s| s / p.dt)
    }
}

fn main() {
    let a: Vec<_> = std::env::args().collect();
    let sr: usize = a[3].parse().unwrap();
    let duration: f64 = a[4].parse().unwrap();
    let mut rig = PairBridge::new(
        a[1].parse().unwrap(),
        a[2].parse().unwrap(),
        sr as u32,
        &a[5],
    );
    let gap: f64 = a[6].parse().unwrap();
    let step = (gap * sr as f64).round() as usize;
    if gap > 0. {
        rig.launch()
    }
    let mut sink = BufWriter::new(std::io::stdout().lock());
    let mut info = BufWriter::new(std::io::stderr().lock());
    let mut same = if a[5] == "full" && gap == 0. {
        Some(Piano::new(
            a[1].parse().unwrap(),
            a[2].parse().unwrap(),
            sr as u32,
            Trial::Full,
        ))
    } else {
        None
    };
    let mut delta = 0.0_f64;
    let mut removed = 0.;
    for i in 0..(duration * sr as f64).round() as usize {
        if step > 0 && i == step {
            if let Some(mask) = a.get(7) {
                removed = rig.remove_state(mask.parse().unwrap());
            }
            rig.launch()
        }
        let y = rig.next();
        if let Some(p) = same.as_mut() {
            let o = p.step();
            delta = delta.max((o.l - y[0]).abs()).max((o.r - y[1]).abs());
        }
        for x in [
            y[0],
            y[1],
            rig.last_force.iter().sum(),
            rig.reactions[0],
            rig.reactions[1],
        ] {
            sink.write_all(&(x as f32).to_le_bytes()).unwrap();
        }
        if i % 32 == 0 || rig.last_force.iter().any(|&f| f > 0.) {
            rig.audit()
        }
        if (i + 1) % (sr / 40) == 0 {
            let e = rig.energy();
            for (j, s) in rig.base.strings.iter().enumerate() {
                let b = port(rig.b, rig.side[j]);
                for (m, h) in s.modes.iter().take(12).enumerate() {
                    let z = h.q - h.port * b / h.k;
                    let w = (h.k / h.m).sqrt();
                    writeln!(
                        info,
                        "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
                        i + 1,
                        j,
                        m / 2 + 1,
                        m % 2,
                        h.q,
                        h.v,
                        (-h.v / w).atan2(z),
                        h.energy(b),
                        h.port * z,
                        h.port * h.v / w,
                        rig.b[0],
                        rig.b[1],
                        e[4],
                        rig.heat[2],
                        h.port,
                        rig.jobs[j][m][0],
                        rig.jobs[j][m][1],
                        rig.jobs[j][m][2],
                        rig.transfer[0],
                        rig.transfer[1]
                    )
                    .unwrap();
                }
            }
        }
    }
    rig.audit();
    assert!(delta < 1e-10);
    if a.len() > 7 {
        writeln!(info, "{}", removed).unwrap();
    }
    writeln!(
        info,
        "{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
        rig.base.f0,
        rig.base.rigidity,
        rig.drive,
        rig.worst,
        rig.growth,
        rig.heat[0],
        rig.heat[1],
        rig.heat[2],
        rig.base.contact,
        rig.base.peak_force,
        delta,
        rig.energy()[2],
        rig.energy()[3],
        rig.energy()[4]
    )
    .unwrap();
}
