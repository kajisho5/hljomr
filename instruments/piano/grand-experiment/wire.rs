//! Travelling velocity waves [m/s]. Every path has at least one sample.
//! Fractional delay and dispersion are lossless. Loss FIR is a convex average.
use std::f64::consts::{PI, TAU};
pub fn pitch(key: u8) -> f64 {
    440. * 2f64.powf((key as f64 - 69.) / 12.)
}
pub fn count(key: u8) -> usize {
    if key < 31 {
        1
    } else if key < 46 {
        2
    } else {
        3
    }
}
pub struct Path {
    line: Vec<f64>,
    pos: usize,
    coeff: f64,
    buf: [f64; 6],
    frac: f64,
    state: f64,
    loss: f64,
    blur: f64,
    hist: [f64; 2],
}
fn phase(a: f64, w: f64) -> f64 {
    2. * (((1. - a) / (1. + a)) * (w / 2.).tan()).atan() / w
}
impl Path {
    // Match fundamental phase; solve low-frequency cubic group dispersion.
    // B is effective stiffness, not a measured scale specification.
    pub fn new(sr: f64, period: f64, b: f64, loss: f64, blur: f64) -> Self {
        Self::leg(sr, period, period, b, loss, blur)
    }
    fn leg(sr: f64, period: f64, full: f64, b: f64, loss: f64, blur: f64) -> Self {
        let w = TAU / full;
        let n = 6.;
        let coef = if b > 0. {
            let mut d = (6. * period * b / (w * w * n)).cbrt().max(1.);
            for _ in 0..6 {
                d -= (d * d * d - d - 6. * period * b / (w * w * n)) / (3. * d * d - 1.);
            }
            d = d.min((period - 3.) / n);
            (1. - d) / (1. + d)
        } else {
            1.
        };
        let rem = period - n * phase(coef, w) - if blur > 0. { 1. } else { 0. };
        let len = rem.floor() as usize;
        assert!(len >= 1);
        let q = ((rem - len as f64) * w * 0.5).tan() / (w * 0.5).tan();
        let frac = (1. - q) / (1. + q);
        assert!((0.0..=1.).contains(&blur) && loss <= 1. && sr >= 48000.);
        Self {
            line: vec![0.; len],
            pos: 0,
            coeff: coef,
            buf: [0.; 6],
            frac,
            state: 0.,
            loss,
            blur,
            hist: [0.; 2],
        }
    }
    #[inline]
    pub fn read(&self) -> f64 {
        self.line[self.pos]
    }
    #[inline]
    pub fn send(&mut self, mut x: f64) {
        if self.blur > 0. {
            let z = self.hist[0] + self.blur * (0.5 * (x + self.hist[1]) - self.hist[0]);
            self.hist = [x, self.hist[0]];
            x = z;
        }
        if self.coeff != 1. {
            for t in &mut self.buf {
                let y = self.coeff * x + *t;
                *t = x - self.coeff * y;
                x = y;
            }
        }
        let out = self.frac * x + self.state;
        self.state = x - self.frac * out;
        self.line[self.pos] = out * self.loss;
        self.pos += 1;
        if self.pos == self.line.len() {
            self.pos = 0;
        }
    }
}

fn scale(key: u8) -> (f64, f64, f64) {
    let f = pitch(key);
    let length = (0.67 * 2f64.powf((60. - key as f64) / 12.7)).min(2.05);
    let tension = if key < 46 { 820. } else { 725. };
    let z = tension / (2. * length * f);
    let diameter = (tension / (7850. * PI * (length * f).powi(2)))
        .sqrt()
        .min(0.00122);
    let b = PI.powi(3) * 2.0e11 * diameter.powi(4) / (64. * tension * length * length);
    (z, length, b)
}
fn spread(n: usize, i: usize) -> f64 {
    match n {
        1 => 0.,
        2 => [-0.17, 0.17][i],
        _ => [-0.38, 0.07, 0.31][i],
    }
}
pub struct Wire {
    short: Path,
    out: Path,
    back: Path,
    pub z: f64,
    pub q: f64,
    pub gap: f64,
    pub speed: f64,
    pub length: f64,
    pub hit: f64,
    lateral: Option<Box<Wire>>,
    strike: (f64, f64),
    port: (f64, f64),
}
impl Wire {
    pub fn new(sr: f64, key: u8, i: usize, locked: bool, two: bool) -> Self {
        let mut w = Self::axis(sr, key, i, locked, false);
        if two {
            w.lateral = Some(Box::new(Self::axis(sr, key, i, locked, true)));
            w.strike = (0.134 + 0.021 * i as f64).sin_cos();
            w.port = (0.185 - 0.035 * i as f64).sin_cos();
        }
        w
    }
    fn axis(sr: f64, key: u8, i: usize, locked: bool, lateral: bool) -> Self {
        let (z, length, b) = scale(key);
        let f = pitch(key)
            * (1.
                + if locked {
                    0.
                } else {
                    0.001 * spread(count(key), i)
                });
        let f = if lateral { f * 1.00052 + 0.16 } else { f };
        let period = sr / f;
        let fraction = 0.126 + 0.0015 * (i as f64 - 1.);
        let long = period * (1. - fraction);
        let loss = (-(((0.23 + 0.00023 * f) * if lateral { 0.65 } else { 1. }) / f)).exp();
        // Match phase at the fundamental for each leg individually.
        // Allocate bending dispersion to the two longer segments.
        let short = Path::leg(
            sr,
            period * fraction,
            period,
            0.,
            loss,
            (0.052 * (sr / 48000.).powi(2)).min(0.85),
        );
        let leg = || Path::leg(sr, 0.5 * long, period, b / (1. - fraction), 1., 0.);
        Self {
            short,
            out: leg(),
            back: leg(),
            z,
            q: 0.,
            gap: [0.000019, 0., 0.000041][i],
            speed: 2. * f * length,
            length,
            hit: 0.,
            lateral: None,
            strike: (0., 1.),
            port: (0., 1.),
        }
    }
    pub fn steel(&mut self) {
        self.short.blur *= 0.43;
        if let Some(s) = &mut self.lateral {
            s.short.blur *= 0.55;
        }
    }
    pub fn felt(&mut self, d: f64, sr: f64, steel: bool) {
        let b = (0.052 * (sr / 48000.).powi(2)).min(0.85);
        self.short.blur =
            (b * (if steel { 0.43 } else { 1. }) + 0.36 * d * (sr / 48000.).powi(2)).min(0.94);
        if let Some(l) = &mut self.lateral {
            l.short.blur =
                (b * (if steel { 0.55 } else { 1. }) + 0.36 * d * (sr / 48000.).powi(2)).min(0.94);
        }
    }
    pub fn incident(&self) -> f64 {
        self.strike.1 * (self.short.read() + self.back.read())
            + self.strike.0 * self.lateral.as_ref().map_or(0., |s| s.incident())
    }
    pub fn arriving(&self) -> f64 {
        self.port.1 * self.out.read()
            + self.port.0 * self.lateral.as_ref().map_or(0., |s| s.arriving())
    }
    // Work of the contact force: F*v with v = a+b+F/(2Z).
    pub fn step(&mut self, sr: f64, bridge: f64, damper: f64) {
        let a = self.short.read();
        let b = self.back.read();
        let u = self.out.read();
        let pulse = 0.5 * self.hit / self.z;
        self.q += (self.incident() + pulse) / sr;
        if let Some(s) = &mut self.lateral {
            s.hit = self.hit * self.strike.0;
            s.step(sr, bridge * self.port.0, damper);
        }
        let pulse = pulse * self.strike.1;
        self.short.send(-(b + pulse) * damper);
        self.out.send(a + pulse);
        self.back.send(bridge * self.port.1 - u);
    }
}

// Unstruck vertical waves. Transformer ratio scales both effort and flow.
// Single bridge coordinate; no separate bass-bridge propagation yet.
pub struct Return {
    path: Path,
    coeff: f64,
    z: f64,
    pub key: u8,
    pub rate: f64,
}
impl Return {
    pub fn unison(sr: f64, k: u8, i: usize, center: u8) -> Self {
        let (z, _, b) = scale(k);
        let f = pitch(k) * (1. + 0.001 * spread(count(k), i));
        let a = 0.68 * (-0.026 * (k as f64 - center as f64).abs()).exp();
        let path = Path::new(
            sr,
            sr / f,
            b,
            (-0.00035 - 0.26 / f).exp(),
            (0.09 * (sr / 48000.).powi(2)).min(0.8),
        );
        Self {
            path,
            coeff: a,
            z,
            key: k,
            rate: (-37. / f).exp(),
        }
    }
    pub fn duplex(sr: f64, k: u8, i: usize) -> Self {
        let (z, _, _) = scale(k);
        let f = pitch(k) * (5.035 + 0.003 * i as f64);
        let path = Path::new(sr, sr / f, 0., (-4.8 / f).exp(), 0.045);
        Self {
            path,
            coeff: 0.55,
            z,
            key: 0,
            rate: 1.,
        }
    }
    pub fn z(&self) -> f64 {
        self.z * self.coeff * self.coeff
    }
    pub fn drive(&self) -> f64 {
        2. * self.z * self.coeff * self.path.read()
    }
    pub fn step(&mut self, bridge: f64, brake: f64) {
        let r = 1. - brake * (1. - self.rate);
        self.path.send((self.path.read() - bridge * self.coeff) * r);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn passive_paths() {
        for sr in [48000., 96000., 192000.] {
            for k in 21..=108 {
                let mut a = Return::unison(sr, k, 0, 68);
                let mut e = 0.;
                for t in 0..10000 {
                    e += a.path.read().powi(2);
                    a.path.send(if t == 0 { 1. } else { 0. });
                }
                assert!(e > 0.01 && e <= 1. + 1e-10);
            }
        }
    }
}
