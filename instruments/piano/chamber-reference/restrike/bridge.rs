// EXP-PNO-1808. Offline diagnostic in the scope of ../src/lib.rs.
use std::array::from_fn;
use std::io::{BufWriter, Write};
type Matrix = [V; 3];
fn mul(m: Matrix, x: V) -> V {
    m.map(|r| dot(r, x))
}
fn add(a: V, b: V) -> V {
    from_fn(|i| a[i] + b[i])
}
fn inc(a: &mut V, b: V, w: f64) {
    for i in 0..3 {
        a[i] += b[i] * w;
    }
}
fn outer(m: &mut Matrix, b: V, r: f64) {
    for i in 0..3 {
        inc(&mut m[i], b, r * b[i]);
    }
}
fn inverse(mut a: Matrix) -> Matrix {
    let mut b = [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]];
    for i in 0..3 {
        let d = a[i][i];
        assert!(d.abs() > 1e-12);
        a[i] = a[i].map(|x| x / d);
        b[i] = b[i].map(|x| x / d);
        let (x, y) = (a[i], b[i]);
        for j in 0..3 {
            if i != j {
                let f = -a[j][i];
                inc(&mut a[j], x, f);
                inc(&mut b[j], y, f);
            }
        }
    }
    b
}
#[derive(Clone)]
struct Bank {
    modes: Vec<Mode>,
    arm: V,
    contact: usize,
    heat: f64,
    drive: f64,
    export: f64,
}
#[derive(Clone)]
struct Rig {
    strings: Vec<Bank>,
    board: Vec<(Mode, V)>,
    resistance: f64,
    bridge: V,
    response: Matrix,
    stat: Matrix,
    inv: Matrix,
    cross: Matrix,
    comp: Matrix,
    dt: f64,
    mass: f64,
    hammer: f64,
    vh: f64,
    felt: Felt,
    gaps: V,
    loss: f64,
    board_heat: f64,
    transfer: V,
    peak: f64,
    contact: f64,
    force: V,
}
impl Rig {
    fn new(key: u8, sr: u32, case: &str) -> Self {
        assert!((55..=71).contains(&key));
        let opts: Vec<_> = case.split('+').collect();
        let has = |s| opts.contains(&s);
        for o in &opts {
            assert!(
                [
                    "one", "split", "pair", "three", "two", "sym", "rest", "elastic", "pulse",
                    "constant", "small", "reduce", "heavy", "damped", "wide", "straight",
                    "tension", "density", "bend", "angle", "light", "locked", "dark", "bright",
                    "compound", "moment"
                ]
                .contains(o)
            );
        }
        let n = if has("one") {
            1
        } else if has("pair") || has("split") {
            2
        } else if has("sym") {
            4
        } else {
            3
        };
        let pol = if has("two") || has("sym") { 2 } else { 1 };
        let p = Piano::new(
            key,
            76,
            sr,
            if has("elastic") {
                Trial::Lossless
            } else {
                Trial::Full
            },
        );
        let dt = p.dt;
        let mut board = vec![];
        let mut response = [[0.; 3]; 3];
        let resistance = if has("constant") { 0.00032 } else { 0. };
        let loss = if has("elastic") {
            0.
        } else if has("damped") {
            1.4
        } else {
            1.
        };
        let roll = if has("straight") { 0. } else { 1. };
        // Positive modal residues. The lateral and roll coordinates are
        // metres and 5 mm times angle. Grouping uses positive quadrature.
        let step = if has("small") {
            30
        } else if has("reduce") {
            4
        } else {
            1
        };
        if has("constant") {
            response[0][0] = dt * resistance / 2.;
        } else {
            for (j, band) in p.board.chunks(step).enumerate() {
                let k = band.len() / 2;
                let b = band[k];
                let u = (j * step + k) as f64;
                let f = (b.k / b.m).sqrt() / TAU;
                let scale = (band.len() as f64).sqrt();
                let m = Mode::new(
                    dt,
                    f,
                    b.m,
                    b.drag * dt / (2. * b.m) * if has("damped") { 1.4 } else { 1. },
                    0.,
                    b.x * scale,
                    b.y * scale,
                );
                let z = b.port * scale;
                if has("split") {
                    board.push((m, [z, 0., 0.]));
                    board.push((m, [0., z, 0.]));
                } else {
                    board.push((
                        m,
                        [
                            z,
                            z * (0.16 + 0.09 * (u * 0.91).sin()),
                            roll * z * 0.09 * (f / 2000.).sqrt() * (1.618 * u + 0.3).sin(),
                        ],
                    ));
                }
            }
            if has("moment") {
                let start = board.partition_point(|(m, _)| (m.k / m.m).sqrt() < TAU * 3600.);
                let high = board.split_off(start);
                for band in high.chunks(12) {
                    if band.len() <= 3 {
                        board.extend_from_slice(band);
                        continue;
                    }
                    // Factor the top three columns of the 5x5 static Gram
                    // matrix. The two final rows are passive observations.
                    let mut gram = [[0.; 3]; 5];
                    for (m, g) in band {
                        for (i, x) in [g[0], g[1], g[2], m.x, m.y].into_iter().enumerate() {
                            inc(&mut gram[i], *g, x / m.k);
                        }
                    }
                    let mut l = [[0.; 3]; 5];
                    let mid = band[band.len() / 2].0;
                    for j in 0..3 {
                        for i in j..5 {
                            let t = gram[i][j] - dot(l[i], l[j]);
                            l[i][j] = if i == j { t.sqrt() } else { t / l[j][j] };
                        }
                        let mut pole = mid;
                        pole.x = l[3][j] * mid.k.sqrt();
                        pole.y = l[4][j] * mid.k.sqrt();
                        board.push((pole, from_fn(|i| l[i][j] * mid.k.sqrt())));
                    }
                    for i in 0..5 {
                        for j in 0..3 {
                            assert!((dot(l[i], l[j]) - gram[i][j]).abs() < 1e-12 * gram[0][0]);
                        }
                    }
                }
            }
            // Local bridge resonances added to plate displacement.
            let mass: f64 = if has("heavy") { 1.45 } else { 1. };
            for (f, m, s, g, x, y) in [
                (1560., 0.92, 260., [0.15, 0., 0.], 0.11, 0.13),
                (2130., 0.54, 320., [0., 0.12, 0.], 0.045, -0.056),
                (2940., 0.36, 370., [0., 0., 0.09 * roll], 0.033, -0.037),
            ] {
                let pole = Mode::new(dt, f / mass.sqrt(), m * mass, s * loss / mass, 0., x, y);
                if has("split") {
                    if g[0] > 0. {
                        board.push((pole, g));
                        board.push((pole, [0., g[0], 0.]));
                    }
                } else {
                    board.push((pole, g));
                }
            }
            for &(b, g) in &board {
                outer(&mut response, g, 0.5 * b.r);
            }
        }
        let mut strings = vec![];
        let mut stat = [[0.; 3]; 3];
        let mut cross = [[0.; 3]; 3];
        let mut local = [0.; 3];
        let mut gaps = [0.1; 3];
        for i in 0..n {
            let side = if i == 3 {
                2.2
            } else {
                i as f64 - ((n.min(3) - 1) as f64) * 0.5
            };
            let a = (0.075 + 0.025 * side)
                + if has("angle") || has("compound") {
                    0.08
                } else {
                    0.
                };
            let direct = i < 3 && (!has("rest") || i == 0) && !has("pulse");
            if direct {
                gaps[i] = 6e-6 * (side + 0.3).powi(2);
            }
            let t = if has("tension") { 1.001 } else { 1. };
            let mu = if has("density") { 1.001 } else { 1. };
            let ei = if has("bend") || has("compound") {
                1. + 0.03 * side
            } else {
                1.
            };
            let detune = if has("locked") {
                0.
            } else {
                side * (p.f0 * 0.00038).min(0.235)
            };
            let ratio = if i == 3 { 2. } else { 1. };
            let t0 = (1. + detune / p.f0).powi(2) * (1. + p.rigidity) - p.rigidity;
            let tension = t * t0;
            let fstar = p.f0 / (1. + p.rigidity).sqrt();
            let arm = if has("wide") { 1.6 } else { 1. };
            for d in 0..pol {
                let g = if has("split") {
                    if i == 0 { [1., 0., 0.] } else { [0., 1., 0.] }
                } else if d == 0 {
                    [1., 0., arm * side]
                } else {
                    [0., 1., -arm]
                };
                let mut modes = vec![];
                for (j, old) in p.strings[1].modes.iter().skip(d).step_by(2).enumerate() {
                    let h = (j + 1) as f64;
                    let base = h
                        * fstar
                        * ratio
                        * ((tension + ei * p.rigidity * ratio * ratio * h * h) / mu).sqrt();
                    let freq = if d == 0 {
                        base
                    } else {
                        base + h * (0.17 + 0.00047 * p.f0)
                    };
                    if freq > 15000. {
                        break;
                    }
                    let eff = if d == 1 && (has("light") || has("compound")) {
                        0.45
                    } else {
                        1.
                    };
                    let m = old.m * mu * eff / ratio;
                    let hit = if direct {
                        old.x
                            * if d == 0 {
                                a.cos() / 0.075_f64.cos()
                            } else {
                                a.sin() / 0.075_f64.sin()
                            }
                    } else {
                        0.
                    };
                    let port = p.strings[1].modes[2 * j].port * tension * ratio;
                    let mut mode =
                        Mode::new(dt, freq, m, old.drag * dt / (2. * old.m), port, hit, 0.);
                    if has("pulse") && i < 3 && (!has("rest") || i == 0) && j < 6 && d == 0 {
                        mode.v = if has("dark") && i == 1 { -1. } else { 1. };
                    }
                    outer(&mut stat, g, port * port * (1. / mode.k - 0.5 * mode.r));
                    if direct {
                        inc(&mut cross[i], g, port * hit * mode.r);
                        local[i] += hit * hit * mode.r;
                    }
                    modes.push(mode);
                }
                strings.push(Bank {
                    modes,
                    arm: g,
                    contact: i.min(2),
                    heat: 0.,
                    drive: 0.,
                    export: 0.,
                });
            }
        }
        let inv = inverse(from_fn(|i| {
            let mut a = mul(stat, response[i]);
            a[i] += 1.;
            a
        }));
        let comp = from_fn(|i| {
            from_fn(|j| {
                dt * dt / (2. * p.mh)
                    + 0.5 * dot(cross[i], mul(inv, mul(response, cross[j])))
                    + if i == j { local[i] } else { 0. }
            })
        });
        Self {
            strings,
            board,
            resistance,
            bridge: [0.; 3],
            response,
            stat,
            inv,
            cross,
            comp,
            dt,
            mass: p.mh,
            hammer: 0.,
            vh: if has("pulse") { 0. } else { p.speed },
            felt: p.felt,
            gaps,
            loss: 0.,
            board_heat: 0.,
            transfer: [0.; 3],
            peak: 0.,
            contact: 0.,
            force: [0.; 3],
        }
    }
    fn compress(&self) -> V {
        let mut d = self.gaps.map(|x| self.hammer - x);
        for s in &self.strings {
            for m in &s.modes {
                d[s.contact] -= m.x * m.q;
            }
        }
        d
    }
    fn audit(&self) -> (f64, f64, f64, f64) {
        let board = self.board.iter().map(|(m, _)| m.energy(0.)).sum::<f64>();
        let mut e = board
            + 0.5 * self.mass * self.vh * self.vh
            + self
                .compress()
                .map(|d| self.felt.pot(d))
                .iter()
                .sum::<f64>();
        let mut heat = self.loss + self.board_heat;
        let mut defect = (board + self.board_heat - self.transfer.iter().sum::<f64>()).abs();
        let mut exported = 0.;
        let mut passive = 0.;
        for s in &self.strings {
            let b = dot(self.bridge, s.arm);
            let es = s.modes.iter().map(|m| m.energy(b)).sum::<f64>();
            e += es;
            heat += s.heat;
            defect = defect.max((es + s.heat + s.export - s.drive).abs());
            exported += s.export;
            if s.drive == 0. {
                passive += es;
            }
        }
        (
            e,
            heat,
            defect.max((exported - self.transfer.iter().sum::<f64>()).abs()),
            passive,
        )
    }
    fn advance(&mut self, live: bool) -> [f64; 2] {
        let old = self.bridge;
        let mut q = [0.; 3];
        if self.resistance > 0. {
            q = old;
        }
        for (m, g) in &mut self.board {
            m.free();
            inc(&mut q, *g, m.q + 0.5 * m.dx);
        }
        let d = if live { self.compress() } else { [0.; 3] };
        let mut u = d.map(|x| x + self.vh * self.dt);
        let mut f = [0.; 3];
        for bank in &mut self.strings {
            let mut free = 0.;
            for m in &mut bank.modes {
                m.free();
                free += m.port * (m.q + 0.5 * m.dx);
                if live {
                    u[bank.contact] -= m.x * m.dx;
                }
            }
            inc(&mut f, bank.arm, free);
        }
        let position = |v: V| mul(self.inv, add(q, mul(self.response, v)));
        self.force = [0.; 3];
        if live {
            let b = position(f);
            for i in 0..3 {
                u[i] -= dot(self.cross[i], b);
            }
            self.force = self.felt.solve(d, u, self.comp);
            for i in 0..3 {
                inc(&mut f, self.cross[i], 0.5 * self.force[i]);
            }
            let sum = self.force.iter().sum::<f64>();
            assert!(self.force.iter().all(|x| *x >= 0.));
            if sum > 0. {
                self.contact += self.dt;
                self.peak = self.peak.max(sum);
            }
        }
        let force = self.force.iter().sum::<f64>();
        self.hammer += self.dt * (self.vh - 0.5 * self.dt * force / self.mass);
        self.vh -= self.dt * force / self.mass;
        let b = position(f);
        let k = mul(self.stat, b);
        let reaction = from_fn(|i| f[i] - k[i]);
        let mut y = [0.; 2];
        self.bridge = [0.; 3];
        for (m, g) in &mut self.board {
            self.board_heat += m.finish(dot(*g, reaction));
            inc(&mut self.bridge, *g, m.q);
            y[0] += m.x * m.dx;
            y[1] += m.y * m.dx;
        }
        if self.resistance > 0. {
            let dx = self.dt * self.resistance * reaction[0];
            self.bridge[0] = old[0] + dx;
            self.board_heat += dx * reaction[0];
            y = [dx, dx];
        }
        let db = from_fn(|i| self.bridge[i] - old[i]);
        for i in 0..3 {
            self.transfer[i] += reaction[i] * db[i];
        }
        for bank in &mut self.strings {
            let mid = dot(b, bank.arm);
            let dx = dot(db, bank.arm);
            for m in &mut bank.modes {
                let hit = m.x * self.force[bank.contact];
                bank.heat += m.finish(hit + m.port * mid);
                bank.drive += hit * m.dx;
                bank.export += m.port * (m.q - 0.5 * m.dx - m.port * mid / m.k) * dx;
            }
        }
        if live {
            let z = self.compress();
            for i in 0..3 {
                let heat =
                    self.force[i] * (z[i] - d[i]) - self.felt.pot(z[i]) + self.felt.pot(d[i]);
                assert!(heat >= -1e-11);
                self.loss += heat;
            }
        }
        y.map(|x| x / self.dt)
    }
}
