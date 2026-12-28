//! EXP121–140. Additional hypotheses, disabled on the reference path.
//! The chassis is a radiation model, not another force on the string solver.
use super::{K, Key, PI, Scale, ease};

pub const ALL: u32 = (1 << 20) - 1;
#[derive(Clone, Copy, Default)]
pub(super) struct Trials(pub u32);
impl Trials {
    pub fn on(self, n: u32) -> bool {
        self.0 & (1 << (n - 121)) != 0
    }
    pub fn voice(self, k: &mut Key, scale: Scale) {
        let midi = f64::from(k.midi);
        let treble = ease((midi - 72.) / 21.);
        let mid = middle(midi);
        let bass = 1. - ease((midi - 37.) / 12.);
        let wrap = scale.outer / scale.core - 1.;
        let s = &mut k.string;
        if self.on(125) {
            // Additional moving mass at the winding, bounded by the scale break.
            s.mass *= 1. + 0.09 * bass * wrap;
        }
        for i in 0..K {
            if s.w2[i] == 0. {
                continue;
            }
            let n = (i + 1) as f64;
            if self.on(124) {
                // End loss proportional to squared bending frequency.
                s.damping[i] += treble * 7.5 * s.w2[i] / (2. * PI * 9000.).powi(2);
            }
            if self.on(126) && bass > 0. && i > 0 {
                // Residual compliance at the bare/wound transition. Anchor n=1.
                let q = PI * scale.bare / scale.length;
                let r =
                    (1. - 0.002 * bass * wrap * ((q * n).sin().powi(2) - q.sin().powi(2))).powi(2);
                s.w2[i] *= r;
                if i < 2 {
                    s.split[i] *= r;
                }
            }
            if self.on(127) {
                s.bridge[i] *= 1. + 0.13 * bass / (1. + 0.05 * n * n);
            }
            if self.on(128) && i == 1 {
                s.split[i] *= 1. - 0.34 * mid;
            }
        }
    }
    pub fn strike(self, key: u8, v: f64) -> (f64, f64, f64) {
        let midi = f64::from(key);
        let t = ease((midi - 72.) / 21.);
        let m = middle(midi);
        let point = if self.on(121) {
            0.008 * t * (1. - 0.4 * v)
        } else {
            0.
        };
        let mut width = 1.;
        if self.on(122) {
            width += t * (0.83 - 0.68 * v);
        }
        if self.on(130) {
            width += m * (0.95 - 0.8 * v);
        }
        let stiffness = if self.on(123) {
            1. + t * (0.27 * v * v - 0.15)
        } else {
            1.
        };
        (point, width, stiffness)
    }
}
pub(super) fn middle(midi: f64) -> f64 {
    ease((midi - 43.) / 14.) * (1. - ease((midi - 68.) / 16.))
}

// Three panel regions, iron frame, rim, lid, leg assembly, in that order.
// Each tuple connects two nodes by a spring (Hz for unit mass) and a
// viscous element (s^-1). Coefficients describe a reduced model, not measurements.
const LINKS: [(usize, usize, f64, f64); 10] = [
    (0, 1, 74., 7.),
    (1, 2, 115., 8.),
    (0, 3, 92., 3.),
    (2, 3, 148., 5.),
    (0, 4, 62., 5.),
    (1, 4, 76., 9.),
    (3, 4, 78., 6.),
    (4, 5, 61., 4.),
    (4, 6, 53., 5.),
    (3, 6, 49., 2.),
];
#[derive(Default)]
pub(super) struct Chassis {
    pub loss: u8,
    x: [f64; 7],
    v: [f64; 7],
    spring: [f64; 7],
    drag: [f64; 7],
    links: [[f64; 2]; 10],
    drive: f64,
}
impl Chassis {
    pub fn tune(&mut self, t: Trials, dt: f64, lid: f32, floor: f32, scale: f64) {
        self.drive = dt * 310.;
        for (i, hz) in [119., 287., 873., 463., 146., 217., 63.]
            .into_iter()
            .enumerate()
        {
            let hz = hz
                * match i {
                    0..=2 => scale,
                    5 => 1. - 0.08 * lid as f64,
                    _ => 1.,
                };
            self.spring[i] = 4. * (PI * dt * hz).sin().powi(2);
            let extra = match i {
                0 if self.loss & 1 != 0 => 205.,
                1 if self.loss & 2 != 0 => 150.,
                2 if self.loss & 4 != 0 => 104.,
                _ => 0.,
            };
            self.drag[i] = (-dt * ([24., 29., 56., 9., 21., 25., 19.][i] + extra)).exp();
        }
        for (j, (_, _, hz, d)) in LINKS.iter().copied().enumerate() {
            let contact = match j {
                7 => 1. - 0.72 * lid as f64,
                8 | 9 => 0.25 + 0.75 * floor as f64,
                _ => 1.,
            };
            self.links[j] = if t.on(131 + j as u32) {
                [contact * (2. * PI * dt * hz).powi(2), contact * dt * d]
            } else {
                [0.; 2]
            };
        }
    }
    pub fn clear(&mut self) {
        self.x.fill(0.);
        self.v.fill(0.);
    }
    fn reaction(&self) -> [f64; 7] {
        let mut a = [0.; 7];
        for (j, (l, r, _, _)) in LINKS.iter().copied().enumerate() {
            let [k, d] = self.links[j];
            let f = k * (self.x[l] - self.x[r]) + d * (self.v[l] - self.v[r]);
            a[l] -= f;
            a[r] += f;
        }
        a
    }
    pub fn radiate(&mut self, input: [f32; 3], out: &mut [f32; 3]) {
        let mut a = self.reaction();
        for i in 0..3 {
            a[i] += self.drive * input[i] as f64;
        }
        for i in 0..7 {
            self.v[i] = (self.v[i] + a[i] - self.spring[i] * self.x[i]) * self.drag[i];
            self.x[i] += self.v[i];
        }
        let [l, m, h, iron, rim, lid, leg] = self.v;
        out[0] += (0.56 * l + 0.41 * leg) as f32;
        out[1] += (0.48 * h + 0.34 * lid) as f32;
        out[2] += (0.42 * m + 0.38 * iron + 0.44 * rim) as f32;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn internal_forces_cancel_and_free_motion_decays() {
        let mut c = Chassis::default();
        c.tune(Trials(ALL), 1. / 44100., 0.4, 0.85, 1.);
        c.x = [1., 2., -3., 4., -1., 2., 0.];
        c.v = [0.2, -0.3, 0., 0.2, 0., 0., 0.];
        assert!(c.reaction().iter().sum::<f64>().abs() < 1e-14);
        for _ in 0..44100 * 3 {
            c.radiate([0.; 3], &mut [0.; 3]);
        }
        assert!(c.x.iter().chain(&c.v).all(|x| x.abs() < 1e-4));
    }
}
