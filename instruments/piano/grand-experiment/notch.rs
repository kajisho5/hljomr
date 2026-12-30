//! Local compliance at the string/bridge contacts. Equal wire impedances.
//! Port variables are force / Z and velocity. All channels use the same
//! characteristic frequency, with separate positive mobilities in the common,
//! antisymmetric (tilt) and second-difference (bend) directions.
use crate::board::ports::{P, Ports, Tap};
use std::array::from_fn;
use std::f64::consts::PI;
pub type V = [f64; 3];
pub fn modes(n: usize) -> [V; 3] {
    let a = 0.5_f64.sqrt();
    let b = 1. / 6_f64.sqrt();
    let c = 1. / 3_f64.sqrt();
    match n {
        1 => [[1., 0., 0.], [0.; 3], [0.; 3]],
        2 => [[a, a, 0.], [-a, a, 0.], [0.; 3]],
        3 => [[c, c, c], [-a, 0., a], [b, -2. * b, b]],
        _ => panic!("one unison only"),
    }
}
fn dot(a: V, b: V) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub struct Notch {
    basis: [V; 3],
    t: f64,
    ratio: V,
    delta: V,
    memory: V,
    pos: V,
    vel: V,
    q: f64,
    den: f64,
}
impl Notch {
    // mu is local series mobility (m/s/N), multiplied by Z for the solver.
    pub fn new(sr: f64, n: usize, z: f64, mu: V, hz: f64, q: f64) -> Self {
        assert!(hz >= 0. && hz < sr * 0.5 && mu.iter().all(|x| x.is_finite() && *x >= 0.));
        let t = (PI * hz / sr).tan();
        let ratio = mu.map(|x| x * z);
        assert!(q.is_finite() && q >= 0. && (q == 0. || t > 0.));
        let den = if q > 0. {
            1. + q * (1. + t * t) / t
        } else {
            1. + t
        };
        let delta = ratio.map(|x| x / (den + x));
        Self {
            basis: modes(n),
            t,
            ratio,
            delta,
            memory: [0.; 3],
            pos: [0.; 3],
            vel: [0.; 3],
            q,
            den,
        }
    }
    // For F/Z = 2u-w, w = v + mu*F_high, trapezoidal discretisation
    // gives w-v = delta*(2u-v-memory), independently in each direction.
    pub fn load(&self, taps: &[Tap], z: f64, load: &mut [Ports; P]) {
        for tap in taps {
            tap.load(load, z);
        }
        for (q, d) in self.basis.iter().zip(self.delta) {
            let mut b = [0.; P];
            for (tap, x) in taps.iter().zip(q) {
                tap.add(&mut b, *x);
            }
            for i in 0..P {
                for j in 0..P {
                    load[i][j] -= z * d * b[i] * b[j];
                }
            }
        }
    }
    pub fn drive(&self, u: V) -> V {
        let mut f = u.map(|x| 2. * x);
        for j in 0..3 {
            let b = self.basis[j];
            let corr = self.delta[j] * (2. * dot(b, u) - self.memory[j]);
            for i in 0..3 {
                f[i] -= b[i] * corr;
            }
        }
        f
    }
    pub fn step(&mut self, u: V, v: V) -> (V, f64) {
        let mut w = v;
        let r: V = from_fn(|i| 2. * u[i] - v[i]);
        let mut heat = 0.;
        for j in 0..3 {
            let b = self.basis[j];
            let hp = (dot(b, r) - self.memory[j]) / (self.den + self.ratio[j]);
            if self.q > 0. {
                // Passive mass, spring and dashpot in parallel. State is
                // scaled so that pos and vel have equal energy weights.
                self.pos[j] += 2. * self.t * hp;
                self.vel[j] = 2. * hp - self.vel[j];
                self.memory[j] = self.q * (self.pos[j] - self.vel[j] / self.t);
            } else {
                self.memory[j] += 2. * self.t * hp;
            }
            heat += self.ratio[j] * hp * hp;
            for i in 0..3 {
                w[i] += b[i] * self.ratio[j] * hp;
            }
        }
        (w, heat)
    }
    // In units Z / sample_rate.
    pub fn storage(&self) -> f64 {
        if self.q > 0. {
            return (0..3)
                .map(|i| {
                    self.ratio[i] * self.q * (self.pos[i].powi(2) + self.vel[i].powi(2))
                        / (4. * self.t)
                })
                .sum();
        }
        if self.t == 0. {
            return 0.;
        }
        (0..3)
            .map(|i| self.ratio[i] * self.memory[i].powi(2) / (4. * self.t))
            .sum()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn local_work_and_reciprocity() {
        for sr in [48000., 96000., 192000.] {
            for (hz, q) in [(0., 0.), (720., 0.), (1400., 0.), (825., 0.6), (1110., 2.)] {
                for n in 1..=3 {
                    let taps: Vec<_> = (0..n)
                        .map(|i| Tap::at(65. + 0.22 * (i as f64 - 1.)))
                        .collect();
                    let z = 3.4;
                    let mut x = Notch::new(sr, n, z, [0.0001, 0.0003, 0.002], hz, q);
                    let mut load = [[0.; P]; P];
                    x.load(&taps, z, &mut load);
                    for m in 0..1024 {
                        let u = from_fn(|i| {
                            if i < n {
                                ((m + 7 * i) as f64 * 0.21).sin()
                            } else {
                                0.
                            }
                        });
                        let p = from_fn(|i| ((m + 9 * i) as f64 * 0.13).cos());
                        let v = from_fn(|i| if i < n { taps[i].read(&p) } else { 0. });
                        let before = x.storage();
                        let f = x.drive(u);
                        let (w, heat) = x.step(u, v);
                        assert!(heat >= 0.);
                        let mut work = 0.;
                        let mut err = [0.; P];
                        for i in 0..n {
                            work += (2. * u[i] - w[i]) * (w[i] - v[i]);
                            taps[i].add(&mut err, z * (f[i] - (2. * u[i] - w[i])));
                        }
                        assert!((work - heat - x.storage() + before).abs() < 1e-12);
                        for i in 0..P {
                            for j in 0..P {
                                err[i] -= load[i][j] * p[j];
                            }
                            assert!(err[i].abs() < 1e-12);
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn local_bend_is_invisible_to_interpolator() {
        let mut f = [0.; P];
        for (i, a) in modes(3)[2].iter().enumerate() {
            Tap::at(68. + (i as f64 - 1.) * 0.22).add(&mut f, *a);
        }
        assert!(f.iter().all(|a| a.abs() < 1e-13));
    }
}
