// Key and keybed, SI units. All geometry, impulses, mode shapes, damping,
// transmission and radiation coefficients are estimates, not measurements.
// One-way observation of the action. Does not load the string solver, model
// backcheck/escapement geometry, or account for energy fed back by the case.
// Estimated key-stop impulses bypass key travel integration. No random source.
use std::f64::consts::{PI, TAU};

#[derive(Default)]
struct Impact {
    elapsed: f64,
    duration: f64,
    peak: f64,
}
impl Impact {
    // Raised cosine approximates a rounded felt impact of impulse J = m Δv.
    fn start(&mut self, delay: f64, duration: f64, impulse: f64) {
        self.elapsed = -delay;
        self.duration = duration;
        self.peak = 2.0 * impulse / duration;
    }
    fn force(&mut self, dt: f64) -> f64 {
        if self.elapsed >= self.duration {
            return 0.0;
        }
        let t = self.elapsed + 0.5 * dt;
        self.elapsed += dt;
        if t <= 0.0 || t >= self.duration {
            return 0.0;
        }
        self.peak * (PI * t / self.duration).sin().powi(2)
    }
    fn cancel_flight(&mut self) {
        if self.elapsed < 0.0 {
            *self = Self::default();
        }
    }
}

struct BedMode {
    k: f64,
    c: f64,
    inv: f64,
    x: f64,
    v: f64,
    drive: f64,
    support: f64,
    pressure: f64,
}

impl BedMode {
    fn new(dt: f64, hz: f64, mass: f64, decay: f64, drive: f64, support: f64, area: f64) -> Self {
        let k = mass * (TAU * hz).powi(2);
        let c = 2.0 * mass * decay;
        Self {
            k,
            c,
            drive,
            support,
            inv: (mass + 0.5 * dt * c + 0.25 * dt * dt * k).recip(),
            x: 0.0,
            v: 0.0,
            // Compact baffled radiator at 0.85 m, signed effective area.
            // Time origin at source; any air-path delay belongs in the mixer.
            // No near field, room, microphone or absolute SPL calibration.
            pressure: 1.2 * area / (TAU * 0.85),
        }
    }
    fn step(&mut self, dt: f64, f: f64) -> [f64; 2] {
        // Implicit midpoint for m x'' + c x' + k x = drive * f.
        let a =
            (self.drive * f - self.k * (self.x + 0.5 * dt * self.v) - self.c * self.v) * self.inv;
        let vm = self.v + 0.5 * dt * a;
        let reaction = self.k * (self.x + 0.5 * dt * vm) + self.c * vm;
        self.x += dt * vm;
        self.v += dt * a;
        [self.support * reaction, self.pressure * a]
    }
}

// Independent low-frequency motion of the supporting case. Linear
// observation from the same action-stop impulse, not acoustic feedback.
// Effective masses, decay constants and signed areas are trial values.
struct Case {
    modes: [BedMode; 5],
}
impl Case {
    fn new(dt: f64, key: u8, area: f64, loss: f64) -> Self {
        assert!(area >= 0. && loss > 0.);
        let pos = 0.12 + 0.76 * (key as f64 - 21.) / 87.;
        let data = [
            (72., 18., 14., 0.23, 1.),
            (91., 13., 18., -0.16, 2.),
            (111., 12., 20., -0.14, 3.),
            (142., 9., 25., 0.078, 4.),
            (183., 8., 31., 0.042, 5.),
        ];
        Self {
            modes: data.map(|(f, m, d, s, i)| {
                BedMode::new(dt, f, m, loss * d, (pos * PI * i).sin(), 0., area * s)
            }),
        }
    }
    fn step(&mut self, dt: f64, force: f64) -> f64 {
        self.modes.iter_mut().map(|m| m.step(dt, force)[1]).sum()
    }
}
pub struct Action {
    case: Option<Case>,
    dt: f64,
    mass: f64,
    finger: Impact,
    key: [BedMode; 3],
    bottom: Impact,
    top: Impact,
    bed: [BedMode; 6],
    delay: Vec<f64>,
    cursor: usize,
    damper_pos: Option<f64>,
    damper_mid: f64,
    damper_vel: f64,
    smooth: f64,
}

impl Action {
    pub fn case(&mut self, key: u8, area: f64, loss: f64) {
        if area > 0. {
            self.case = Some(Case::new(self.dt, key, area, loss));
        }
    }
    pub fn new(sr: f64, key: u8) -> Self {
        assert!(sr.is_finite() && sr >= 16000.0);
        let dt = sr.recip();
        let u = (f64::from(key) - 21.0) / 87.0;
        let x = 0.08 + 0.84 * u;
        // Frequencies in Hz, effective mass kg, amplitude decay 1/s,
        // signed frame transmission, effective area m². Higher modes are
        // increasingly local to the rail, key and felt.
        let modes = [
            (113.0, 3.6, 41.0, 0.021, 0.00725),
            (228.0, 1.9, 66.0, -0.010, -0.0035),
            (413.0, 0.91, 103.0, 0.008, 0.002),
            (745.0, 0.43, 175.0, -0.005, 0.00075),
            (1378.0, 0.19, 294.0, 0.003, -0.0004),
            (2813.0, 0.085, 520.0, 0.001, 0.0001125),
        ];
        let bed = std::array::from_fn(|i| {
            let (hz, m, decay, coupling, area) = modes[i];
            let drive = (PI * (i + 1) as f64 * x).sin();
            BedMode::new(dt, hz, m, decay, drive, coupling, area)
        });
        Self {
            dt,
            case: None,
            mass: 0.032 - 0.009 * u,
            finger: Impact::default(),
            // Reduced key bending modes. Hypothetical effective masses and
            // support reactions, not recordings or coefficients of a real key.
            key: [
                BedMode::new(dt, 288., 0.026, 76., 1., 0.36, 0.0031),
                BedMode::new(dt, 927., 0.010, 140., 0.84, -0.24, 0.0014),
                BedMode::new(dt, 2430., 0.004, 290., 0.60, 0.13, 0.00047),
            ],
            bottom: Impact::default(),
            top: Impact::default(),
            bed,
            // Effective first arrival through rail and rim; storage allocated once.
            delay: vec![0.0; ((0.00036 + 0.00025 * (x - 0.5).abs()) * sr).round() as usize],
            cursor: 0,
            damper_pos: None,
            damper_mid: 0.0,
            damper_vel: 0.0,
            smooth: 1.0 - (-dt / 0.00065).exp(),
        }
    }

    // A separate finger contact, only when the performer actually strikes
    // the key from above. Not implied by the MIDI hammer velocity.
    pub fn finger(&mut self, velocity: u8) {
        let speed = 0.64 * (velocity as f64 / 127.).powf(1.35);
        // Assumed effective finger mass 20 g in a partly inelastic collision.
        let mu = 0.020 * self.mass / (0.020 + self.mass);
        self.finger.start(0., 0.00145 / (1. + speed), mu * speed);
    }
    pub fn down(&mut self, velocity: u8) {
        if velocity == 0 {
            return self.up();
        }
        let v = f64::from(velocity) / 127.0;
        let speed = 0.09 + 0.73 * v.powf(1.35);
        // Note-on occurs near escapement, with ~1.3 mm of travel remaining.
        self.top.cancel_flight();
        self.bottom
            .start(0.0013 / speed, 0.0033 - 0.0015 * v, self.mass * speed);
    }

    pub fn up(&mut self) {
        self.bottom.cancel_flight();
        // Top stop after ~9 mm of free return, opposite momentum.
        self.top.start(0.026, 0.0021, -self.mass * 0.16);
    }

    /// Inputs: total felt/string force in N, external damper closure 0..1.
    /// Returns [force at soundboard in N, direct keybed pressure in Pa].
    pub fn step(&mut self, hammer_force: f64, damper: f64) -> [f64; 2] {
        let d = damper.clamp(0.0, 1.0);
        // First observation sets equilibrium. A two-pole compliant linkage
        // smooths steps in the external control. Inertia = 3 g × 2 mm stroke.
        if self.damper_pos.is_none() {
            self.damper_mid = d;
        }
        let p = *self.damper_pos.get_or_insert(d);
        self.damper_mid += self.smooth * (d - self.damper_mid);
        let v = self.smooth * (self.damper_mid - p) / self.dt;
        self.damper_pos = Some(p + self.dt * v);
        let inertia = 0.003 * 0.002 * (v - self.damper_vel) / self.dt;
        self.damper_vel = v;
        // Small reaction through the hammer shank and damper rail; the
        // string's own bridge force must not enter this port a second time.
        let finger = self.finger.force(self.dt);
        let mut key_p = 0.;
        let mut support = 0.;
        for mode in &mut self.key {
            let [force, p] = mode.step(self.dt, finger);
            key_p += p;
            support += force;
        }
        let f = support + self.bottom.force(self.dt) + self.top.force(self.dt)
            - 0.018 * hammer_force
            - 0.12 * inertia;
        let mut y = [0.0; 2];
        for mode in &mut self.bed {
            let [force, pressure] = mode.step(self.dt, f);
            y[0] += force;
            y[1] += pressure;
        }
        y[1] += key_p;
        if let Some(case) = &mut self.case {
            y[1] += case.step(self.dt, f);
        }
        std::mem::swap(&mut y[0], &mut self.delay[self.cursor]);
        self.cursor = (self.cursor + 1) % self.delay.len();
        y
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn peaks(sr: usize, key: u8, velocity: u8) -> [f64; 2] {
        let mut action = Action::new(sr as f64, key);
        let mut peak = [0.0_f64; 2];
        action.down(velocity);
        for i in 0..sr / 4 {
            let t = i as f64 / sr as f64;
            let h = ((t - 0.001) / 0.0015).clamp(0.0, 1.0);
            let y = action.step(40.0 * (PI * h).sin().powi(2), 0.0);
            for j in 0..2 {
                assert!(y[j].is_finite());
                peak[j] = peak[j].max(y[j].abs());
            }
        }
        peak
    }

    #[test]
    fn response_and_rate() {
        let base = peaks(192000, 68, 76);
        assert!((0.20..0.40).contains(&base[0]) && (0.007..0.015).contains(&base[1]));
        for k in [21, 48, 60, 68, 69, 71, 84, 108] {
            for vel in [38, 76, 115] {
                let p = peaks(48000, k, vel);
                eprintln!("{k} v{vel}  {p:?}");
                assert!((0.0..0.65).contains(&p[0]) && (0.0..0.035).contains(&p[1]));
                assert!(p[0] > 0.0 && p[1] > 0.0);
            }
        }
        for rate in [44100, 48000, 96000, 384000] {
            let p = peaks(rate, 68, 76);
            for j in 0..2 {
                assert!((p[j] / base[j] - 1.0).abs() < 0.03);
            }
        }
    }

    #[test]
    fn impulse_and_modal_work() {
        let dt = 1.0 / 96000.0;
        let mut impact = Impact::default();
        impact.start(0.00314, 0.00217, 0.011);
        let mass = 0.91;
        let mut mode = BedMode::new(dt, 413.0, mass, 103.0, 0.8, 0.008, 0.002);
        let (mut impulse, mut work, mut heat) = (0.0, 0.0, 0.0);
        for _ in 0..9600 {
            let f = impact.force(dt);
            let v = mode.v;
            mode.step(dt, f);
            let midpoint = 0.5 * (v + mode.v);
            impulse += f * dt;
            work += mode.drive * f * midpoint * dt;
            heat += mode.c * midpoint * midpoint * dt;
            let stored = 0.5 * (mass * mode.v.powi(2) + mode.k * mode.x.powi(2));
            assert!((work - heat - stored).abs() < 1e-15);
        }
        assert!((impulse - 0.011).abs() < 1e-9);
    }

    #[test]
    fn quiet_rest_and_causal_paths() {
        let mut a = Action::new(48000.0, 68);
        for _ in 0..500 {
            assert_eq!(a.step(0.0, 1.0), [0.0; 2]);
        }
        let [f, p] = a.step(20.0, 1.0);
        assert_eq!(f, 0.0);
        assert_ne!(p, 0.0);
        assert!((0..50).any(|_| a.step(0.0, 1.0)[0] != 0.0));
        let mut a = Action::new(48000.0, 68);
        a.down(76);
        assert!((0..500).any(|_| a.step(0.0, 0.0)[0] != 0.0));
        for _ in 0..48000 {
            a.step(0.0, 0.0);
        }
        a.up();
        for _ in 0..1200 {
            assert!(a.step(0.0, 0.0)[0].abs() < 1e-12);
        }
        assert!((0..500).any(|_| a.step(0.0, 0.0)[0].abs() > 1e-5));
        for _ in 0..48000 {
            a.step(0.0, 0.0);
        }
        assert!(a.step(0.0, 1.0)[1].abs() > 1e-7);
        for _ in 0..48000 {
            a.step(0.0, 1.0);
        }
        assert!(a.step(0.0, 1.0).iter().all(|v| v.abs() < 1e-12));
    }
}

#[cfg(test)]
mod touch_check {
    use super::*;
    #[test]
    fn finger_can_precede_the_string() {
        let mut a = Action::new(48000., 68);
        assert_eq!(a.step(0., 1.), [0., 0.]);
        a.finger(76);
        let mut peak = [0.0_f64; 2];
        for _ in 0..384 {
            let v = a.step(0., 1.);
            for i in 0..2 {
                peak[i] = peak[i].max(v[i].abs());
            }
        }
        assert!(peak.iter().all(|x| *x > 0. && x.is_finite()));
    }
}
