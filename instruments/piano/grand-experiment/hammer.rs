use crate::wire::Wire;
pub struct Hammer {
    m: f64,
    k: f64,
    dt: f64,
    pub y: f64,
    pub v: f64,
    pub active: bool,
    pub peak: f64,
    pub duration: f64,
    soft: bool,
    pub work: f64,
    pub crown: bool,
    // Fraction of remaining compression allowed to settle per step.
    settle: f64,
    relax: f64,
    imprint: [f64; 3],
}
fn potential(x: f64, crown: bool) -> f64 {
    let z = x.max(0.);
    z * z * z * z.sqrt() * if crown { z / (0.00065 * 4.5) } else { 1. / 3.5 }
}
impl Hammer {
    pub fn new(sr: f64, key: u8, scale: f64) -> Self {
        let m = 0.0092 - 0.000071 * (key as f64 - 55.);
        let k = scale * 1.6e9 * 2f64.powf((key as f64 - 60.) / 18.);
        Self {
            m,
            k,
            dt: 1. / sr,
            y: -0.004,
            v: 0.,
            active: false,
            peak: 0.,
            duration: 0.,
            soft: false,
            work: 0.,
            crown: false,
            settle: 0.,
            relax: 1.,
            imprint: [0.; 3],
        }
    }
    pub fn memory(&mut self, rate: f64) {
        assert!(rate >= 0.);
        self.settle = 1. - (-rate * self.dt).exp();
        self.relax = (-self.dt / 0.115).exp();
    }
    pub fn set_mass_ratio(&mut self, r: f64) {
        self.m *= r;
    }
    pub fn start(&mut self, velocity: u8, soft: bool) {
        self.v = 0.13 + 5.15 * (velocity as f64 / 127.).powf(1.6);
        self.y = -0.00195;
        self.active = true;
        self.peak = 0.;
        self.duration = 0.;
        self.soft = soft;
        self.work = 0.;
    }
    // Secant of the compressive potential times a velocity-dependent loss.
    // Force is unilateral; its excess work over the secant is nonnegative.
    fn contact(&self, d: f64, u: f64, z: f64) -> f64 {
        if d <= 0. && d + self.dt * u <= 0. {
            return 0.;
        }
        let k = self.k * if self.soft { 0.61 } else { 1. };
        let force = |f: f64| {
            let speed = u - 0.5 * f / z;
            let dx = self.dt * speed;
            let gradient = if dx.abs() < 1e-13 {
                d.max(0.).powf(2.5) * if self.crown { d.max(0.) / 0.00065 } else { 1. }
            } else {
                (potential(d + dx, self.crown) - potential(d, self.crown)) / dx
            };
            k * gradient * (1. + (if self.settle > 0. { 0.065 } else { 0.19 }) * speed).max(0.)
        };
        let mut hi = force(0.);
        if hi == 0. {
            return 0.;
        }
        let mut lo = 0.;
        for _ in 0..32 {
            let f = 0.5 * (hi + lo);
            if f < force(f) {
                lo = f;
            } else {
                hi = f;
            }
        }
        0.5 * (lo + hi)
    }
    pub fn step(&mut self, wires: &mut [Wire]) -> f64 {
        if !self.active {
            if self.settle > 0. {
                for u in &mut self.imprint {
                    *u *= self.relax;
                }
            }
            return 0.;
        }
        let mut hi = self.v;

        let shift = wires.len() >= 2;
        let forces = |v: f64, w: &mut [Wire]| {
            let mut sum = 0.;
            for (i, s) in w.iter_mut().enumerate() {
                s.hit = if self.soft && i == 0 && shift {
                    0.
                } else {
                    self.contact(
                        self.y - s.q - s.gap - self.imprint[i],
                        v - s.incident(),
                        s.z,
                    )
                };
                sum += s.hit;
            }
            sum
        };
        let mut total = forces(hi, wires);
        if total > 0. {
            let mut lo = hi - self.dt * total * 0.5 / self.m;
            for _ in 0..30 {
                let v = 0.5 * (lo + hi);
                total = forces(v, wires);
                if v + self.dt * total * 0.5 / self.m > self.v {
                    hi = v;
                } else {
                    lo = v;
                }
            }
            self.duration += self.dt;
        }
        self.peak = self.peak.max(total);
        self.y += self.dt * (self.v - 0.5 * self.dt * total / self.m);
        self.v -= self.dt * total / self.m;
        for (i, s) in wires.iter().enumerate() {
            // Split update after conservative contact. Increasing imprint
            // decreases stored compression energy. Recover at zero load only.
            if self.settle > 0. {
                let q = s.q + self.dt * (s.incident() + s.hit / (2. * s.z));
                let d = self.y - q - s.gap;
                if d <= 0. {
                    self.imprint[i] *= self.relax;
                } else if s.hit > 0. {
                    self.imprint[i] += self.settle * (d - self.imprint[i]).max(0.);
                }
            }
            self.work += self.dt * s.hit * (s.incident() + s.hit / (2. * s.z));
        }
        if self.v < 0. && self.y < -0.003 && total == 0. {
            self.active = false;
        }
        total
    }
}
#[cfg(test)]
mod strike_tests {
    use super::*;
    #[test]
    fn memory_is_passive_and_recovers() {
        let sr = 48000.;
        let mut w: Vec<_> = (0..3)
            .map(|i| Wire::trial(sr, 68, i, false, true, 0.122, 1.28))
            .collect();
        let mut h = Hammer::new(sr, 68, 0.7);
        h.crown = true;
        h.memory(175.);
        for velocity in [115, 38, 76, 76] {
            h.start(velocity, false);
            let e = 0.5 * h.m * h.v * h.v;
            for _ in 0..4800 {
                h.step(&mut w);
                for s in &mut w {
                    s.step(sr, 0., 1.);
                }
            }
            assert!(!h.active && h.work + 0.5 * h.m * h.v * h.v <= e * 1.000001);
            let z = h.imprint;
            for _ in 0..4800 {
                h.step(&mut w);
                for s in &mut w {
                    s.step(sr, 0., 1.);
                }
            }
            for (i, u) in z.into_iter().enumerate() {
                assert!(u > 0. && h.imprint[i] < u);
            }
        }
    }
    #[test]
    fn hammer_does_not_supply_extra_work() {
        for sr in [48000., 96000., 192000.] {
            for key in [33, 36, 48, 55, 57, 60, 65, 68, 69, 70, 71, 72, 73, 76, 84] {
                for velocity in [8, 38, 76, 115, 127] {
                    let mut w: Vec<_> = (0..crate::wire::count(key))
                        .map(|i| Wire::new(sr, key, i, false, true))
                        .collect();
                    let mut h = Hammer::new(sr, key, 0.78);
                    h.crown = true;
                    h.start(velocity, false);
                    let initial = 0.5 * h.m * h.v * h.v;
                    for _ in 0..(sr * 0.04) as usize {
                        let f = h.step(&mut w);
                        assert!(f >= 0. && f.is_finite());
                        for wire in &mut w {
                            wire.step(sr, 0., 1.);
                        }
                        if !h.active {
                            break;
                        }
                    }
                    assert!(
                        h.peak > 0.
                            && h.work > 0.
                            && h.work + 0.5 * h.m * h.v * h.v <= initial * 1.000001,
                        "sr={sr} k={key} vel={velocity}"
                    );
                }
            }
        }
    }
}
