//! EXP-PNO-1829. A shared bridge sampled at eight stations.
//! The force interpolation and the velocity interpolation are transposes.
use super::*;
use std::array::from_fn;
use std::io::Write;

pub const NODES: usize = 8;
pub const P: usize = NODES * 2;
pub type Ports = [f64; P];
type Mat = [Ports; P];
const ANCHORS: [f64; NODES] = [32., 46., 54., 60., 65., 69., 75., 91.];

#[derive(Clone, Copy)]
pub struct Tap(usize, f64);
impl Tap {
    pub fn at(k: f64) -> Self {
        let i = ANCHORS
            .partition_point(|x| *x < k)
            .saturating_sub(1)
            .min(NODES - 2);
        Self(
            i,
            ((k - ANCHORS[i]) / (ANCHORS[i + 1] - ANCHORS[i])).clamp(0., 1.),
        )
    }
    pub fn roll(self) -> Self {
        Self(self.0 + NODES, self.1)
    }
    pub fn read(self, v: &Ports) -> f64 {
        let Self(i, t) = self;
        v[i] * (1. - t) + v[i + 1] * t
    }
    pub fn add(self, v: &mut Ports, f: f64) {
        let Self(i, t) = self;
        v[i] += (1. - t) * f;
        v[i + 1] += t * f;
    }
    pub fn load(self, z: &mut Mat, r: f64) {
        let Self(i, t) = self;
        self.add(&mut z[i], (1. - t) * r);
        self.add(&mut z[i + 1], t * r);
    }
}
#[inline]
fn dot(a: &Ports, b: &Ports) -> f64 {
    (0..P).map(|i| a[i] * b[i]).sum()
}
fn mv(a: &Mat, b: &Ports) -> Ports {
    a.map(|x| dot(&x, b))
}
fn inverse(mut a: Mat) -> Mat {
    let mut b: Mat = from_fn(|i| from_fn(|j| if i == j { 1. } else { 0. }));
    for i in 0..P {
        let d = a[i][i];
        assert!(d.abs() > 1e-10);
        for j in 0..P {
            a[i][j] /= d;
            b[i][j] /= d;
        }
        for k in 0..P {
            if k == i {
                continue;
            }
            let r = a[k][i];
            for j in 0..P {
                a[k][j] -= r * a[i][j];
                b[k][j] -= r * b[i][j];
            }
        }
    }
    b
}
// EXP-PNO-1884. Local and distributed bridge loads share the same
// generalized coordinates. Integrate sin(ax) sin(by) over an oblique
// Gaussian by separating the two oblique plane waves. The derivative
// uses the same footprint. No post-processing of the audio.
#[derive(Clone, Copy)]
pub struct Footprint {
    pub local: f64, // fraction of force applied near the pins
    pub angle: f64, // major axis of the distributed part, radians
}
impl Footprint {
    fn shape(self, a: f64, b: f64, x: f64, y: f64, width: f64, dx: f64, dy: f64) -> (f64, f64) {
        let (s, c) = self.angle.sin_cos();
        let local = (-0.5 * ((0.015 * a).powi(2) + (0.009 * b).powi(2))).exp();
        let plane = |by: f64| {
            let long = 0.028 * width * (a * c + by * s);
            let short = 0.014 * width * (by * c - a * s);
            let shared = (-0.5 * (long * long + short * short)).exp();
            let gain = (1. - self.local) * shared + self.local * local;
            let (sin, cos) = (x * a + y * by).sin_cos();
            (cos * gain, -(dx * a + dy * by) * sin * gain)
        };
        let (m, dm) = plane(-b);
        let (p, dp) = plane(b);
        (0.5 * (m - p), 0.5 * (dm - dp))
    }
}
// EXP-PNO-1886. Columns of a mass-normalized generalized eigenbasis.
// Map both drive and observation with the same real matrix. Initial state
// is rest. The retained modal coordinates still have reference mass MASS.
fn transform(body: &mut Board, ports: &mut [Ports], matrix: &[u8]) {
    let n = ports.len();
    assert_eq!(matrix.len(), n * (n + 1) * 8);
    let old: Vec<_> = body
        .modes
        .iter()
        .zip(ports.iter())
        .map(|(m, g)| (m.area, m.bed, *g))
        .collect();
    for ((m, g), row) in body
        .modes
        .iter_mut()
        .zip(ports)
        .zip(matrix.chunks_exact((n + 1) * 8))
    {
        let mut values = row
            .chunks_exact(8)
            .map(|b| f64::from_le_bytes(b.try_into().unwrap()));
        let f = values.next().unwrap();
        assert!(f > 0. && f * body.dt < 0.48);
        m.shape[0] = f;
        m.t = (std::f64::consts::PI * f * body.dt).tan();
        let loss = (9. + 0.060 * f) * body.dt;
        m.r = 1. / (1. + m.t * m.t + loss);
        #[cfg(test)]
        {
            m.loss = loss;
        }
        m.area.fill(0.);
        m.bed = 0.;
        g.fill(0.);
        for (w, (area, bed, tap)) in values.zip(&old) {
            assert!(w.is_finite());
            m.bed += w * bed;
            for (v, q) in m.area.iter_mut().zip(area) {
                *v += w * q;
            }
            for (v, q) in g.iter_mut().zip(tap) {
                *v += w * q;
            }
        }
    }
}
pub struct Plate {
    basis: Option<Vec<u8>>,
    body: Board,
    shapes: Vec<Ports>,
    y: Mat,
    z: Mat,
    inv: Mat,
    pub force: Ports,
    pub channels: usize,
}
impl Plate {
    pub fn new(
        mut body: Board,
        z: Mat,
        common: bool,
        loading: f64,
        width: f64,
        slip: f64,
        arm: f64,
        direction: f64,
        patch: Footprint,
        basis: Option<Vec<u8>>,
    ) -> Self {
        let (dy, dx) = direction.sin_cos();
        assert!((0.0..=1.).contains(&patch.local) && patch.angle.is_finite());
        assert!(arm.abs() <= 0.08 && direction.is_finite() && (!common || arm == 0.));
        let mut y = [[0.; P]; P];
        let h = body.dt / (2. * MASS);
        let mut shapes = Vec::new();
        for m in &mut body.modes {
            let [_, a, b, mult] = m.shape;
            let g: Ports = from_fn(|i| {
                let key = ANCHORS[i % NODES];
                if i >= NODES && arm == 0. {
                    return 0.;
                }
                if common {
                    return m.g;
                }
                let k = key - 60.;
                let (x, y) = if key < 46. {
                    (0.43, 0.967)
                } else {
                    (0.697 + 0.012 * k, 0.622 - 0.010 * k)
                };
                if patch.local != 0. || patch.angle != 0. {
                    let (w, slope) = patch.shape(a, b, x, y, width, dx, dy);
                    return loading * mult * if i >= NODES { -arm * slope } else { w };
                }
                // Virtual work of horizontal force at height arm. Same
                // footprint and loading for slope and normal displacement.
                if i >= NODES {
                    return -arm
                        * loading
                        * mult
                        * (dx * a * (x * a).cos() * (y * b).sin()
                            + dy * b * (x * a).sin() * (y * b).cos())
                        * (-0.5 * width * width * ((0.028 * a).powi(2) + (0.014 * b).powi(2)))
                            .exp();
                }
                loading
                    * mult
                    * (x * a).sin()
                    * (y * b).sin()
                    * (-0.5 * width * width * ((0.028 * a).powi(2) + (0.014 * b).powi(2))).exp()
            });
            shapes.push(g);
        }
        if let Some(matrix) = &basis {
            transform(&mut body, &mut shapes, matrix);
        }
        for (m, g) in body.modes.iter().zip(&shapes) {
            for i in 0..P {
                for j in 0..P {
                    y[i][j] += h * m.r * g[i] * g[j];
                }
            }
        }
        // V = free + Y(drive-ZV); both Y and Z are symmetric PSD.
        // A passive series mobility for losses at the bridge notch and
        // unresolved local deformation. Total port speed includes slip*F.
        assert!(slip >= 0.);
        for (i, row) in y.iter_mut().take(NODES).enumerate() {
            row[i] += slip;
        }
        let inv = inverse(from_fn(|i| {
            from_fn(|j| dot(&y[i], &z[j]) + if i == j { 1. } else { 0. })
        }));
        Self {
            body,
            shapes,
            basis,
            y,
            z,
            inv,
            force: [0.; P],
            channels: if arm == 0. { NODES } else { P },
        }
    }
    // Reset only modal state. The external pressure observation must
    // also discard pre-fork forces, keeping the separate action path.
    pub fn diagnostic_rest(&mut self) {
        for m in &mut self.body.modes {
            m.x = 0.;
            m.v = 0.;
        }
    }
    pub fn dump(&self, mut file: impl Write) {
        for (m, g) in self.body.modes.iter().zip(&self.shapes) {
            let [f, a, b, mult] = m.shape;
            write!(file, "{f} {} {a} {b} {mult}", 9. + 0.060 * f).unwrap();
            for x in &g[..self.channels] {
                write!(file, " {x}").unwrap();
            }
            writeln!(file, " {}", m.bed).unwrap();
        }
        if let Some(basis) = &self.basis {
            file.write_all(b"#basis-f64le\n").unwrap();
            file.write_all(basis).unwrap();
        }
    }
    pub fn step(&mut self, drive: Ports, bed: f64) -> (Ports, [f64; 2]) {
        let h = self.body.dt / (2. * MASS);
        let mut rhs = mv(&self.y, &drive);
        for (m, g) in self.body.modes.iter_mut().zip(&self.shapes) {
            m.half = m.r * (m.v - m.t * m.x + h * m.bed * bed);
            for i in 0..P {
                rhs[i] += m.half * g[i];
            }
        }
        let v = mv(&self.inv, &rhs);
        let load = mv(&self.z, &v);
        self.force = from_fn(|i| drive[i] - load[i]);
        let mut flux = [0.; N];
        #[cfg(test)]
        {
            self.body.bed_velocity = 0.;
        }
        for (m, g) in self.body.modes.iter_mut().zip(&self.shapes) {
            let vm = m.half + m.r * h * dot(g, &self.force);
            m.x += 2. * m.t * vm;
            m.v = 2. * vm - m.v;
            #[cfg(test)]
            {
                self.body.heat += 2. * MASS * m.loss * vm * vm;
                self.body.bed_velocity += vm * m.bed;
            }
            for (p, w) in flux.iter_mut().zip(&m.area) {
                *p += vm * w;
            }
        }
        (v, self.body.listen(flux))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shared_work() {
        check(
            0.,
            Footprint {
                local: 0.,
                angle: 0.,
            },
        );
    }
    #[test]
    fn rolling_work() {
        check(
            0.025,
            Footprint {
                local: 0.,
                angle: 0.,
            },
        );
    }
    #[test]
    fn paired_patch_work() {
        check(
            0.025,
            Footprint {
                local: 0.21,
                angle: -0.69,
            },
        );
    }
    #[test]
    fn patch_gradient_and_axis_limit() {
        for angle in [0., -0.69, 0.49] {
            let p = Footprint { local: 0., angle };
            let f = |h: f64| p.shape(31., 49., 0.81 + h * 0.8, 0.37 + h * 0.6, 2.18, 0.8, 0.6);
            let (w, d) = f(0.);
            if angle == 0. {
                let z = (31.0_f64 * 0.81).sin()
                    * (49.0_f64 * 0.37).sin()
                    * (-0.5
                        * 2.18_f64.powi(2)
                        * ((0.028_f64 * 31.).powi(2) + (0.014_f64 * 49.).powi(2)))
                    .exp();
                assert!((w - z).abs() < 1e-14);
            }
            assert!((d - (f(1e-6).0 - f(-1e-6).0) / 2e-6).abs() < 1e-7);
        }
    }
    fn check(arm: f64, patch: Footprint) {
        let sr = 48000.;
        let mut z = [[0.; P]; P];
        for key in 21..=108 {
            Tap::at(key as f64).load(&mut z, 7.);
            if arm != 0. {
                Tap::at(key as f64).roll().load(&mut z, 7.);
            }
        }
        let mut board = Plate::new(
            Board::new(sr, 68, true),
            z,
            false,
            0.4,
            1.,
            0.000085,
            arm,
            0.876,
            patch,
            None,
        );
        let mut e = 0.;
        for i in 0..4000 {
            let d = from_fn(|n| {
                if i < 650 {
                    (0.021 * (n + 1) as f64 * i as f64).sin()
                } else {
                    0.
                }
            });
            let bed = if i < 77 { 1.5 } else { 0. };
            let (v, _) = board.step(d, bed);
            e += (dot(&board.force, &v) + board.body.bed_velocity * bed
                - 0.000085 * board.force[..NODES].iter().map(|x| x * x).sum::<f64>())
                / sr;
            let stored = board
                .body
                .modes
                .iter()
                .map(|m| 0.5 * MASS * (m.v * m.v + m.x * m.x))
                .sum::<f64>();
            assert!((e - board.body.heat - stored).abs() < 1e-12);
        }
    }
}
