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
}
fn potential(x: f64) -> f64 {
    let z = x.max(0.);
    z * z * z * z.sqrt() / 3.5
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
        }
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
                d.max(0.).powf(2.5)
            } else {
                (potential(d + dx) - potential(d)) / dx
            };
            k * gradient * (1. + 0.19 * speed).max(0.)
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
                    self.contact(self.y - s.q - s.gap, v - s.incident(), s.z)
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
        for s in wires {
            self.work += self.dt * s.hit * (s.incident() + s.hit / (2. * s.z));
        }
        if self.v < 0. && self.y < -0.003 && total == 0. {
            self.active = false;
        }
        total
    }
}
