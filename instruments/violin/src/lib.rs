//! EXP-VLN-001. A single bowed course and a mono radiating body.
#![forbid(unsafe_code)]
use std::f64::consts::TAU;

/// One string, optional left-hand stop up to an octave above the open pitch.
#[derive(Clone, Copy, Debug)]
pub enum Course {
    G,
    D,
    A,
    E,
}
impl Course {
    pub const ALL: [Self; 4] = [Self::G, Self::D, Self::A, Self::E];
    pub fn midi(self) -> u8 {
        [55, 62, 69, 76][self as usize]
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Bow {
    /// Signed bow speed across the string (m/s).
    pub speed: f64,
    /// Normal force in newtons. Zero lifts the bow.
    pub force: f64,
    /// Left-hand deviation, in cents.
    pub cents: f64,
}

impl Bow {
    pub const UP: Self = Self {
        speed: 0.,
        force: 0.,
        cents: 0.,
    };
    pub const NORMAL: Self = Self {
        speed: 0.32,
        force: 0.65,
        cents: 0.,
    };
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Error {
    Rate,
    Pitch,
    Contact,
}

// One round trip from the bow to a termination and back. Third-order
// Lagrange interpolation keeps the fractional length without phase rounding.
const N: usize = 2048;
struct Line {
    x: [f64; N],
    head: usize,
    prev: [f64; 2],
    loss: f64,
    smoothing: f64,
}
impl Line {
    fn new(loss: f64, smoothing: f64) -> Self {
        Self {
            x: [0.; N],
            head: 0,
            prev: [0.; 2],
            loss,
            smoothing,
        }
    }
    fn read(&self, delay: f64) -> f64 {
        // The symmetric reflection filter below contributes one sample.
        debug_assert!((3.0..(N - 2) as f64).contains(&delay));
        let pos = delay - 1.;
        let t = pos - pos.floor();
        let i = (self.head + N - pos as usize) & (N - 1);
        let a = self.x[(i + 1) & (N - 1)];
        let b = self.x[i];
        let c = self.x[(i + N - 1) & (N - 1)];
        let d = self.x[(i + N - 2) & (N - 1)];
        b + t
            * ((c - b)
                + (t - 1.) * (0.5 * (a - 2. * b + c) + (t + 1.) * (d - 3. * c + 3. * b - a) / 6.))
    }
    fn reflect(&mut self, incident: f64) {
        let [p, q] = self.prev;
        self.x[self.head] = -self.loss * (p + self.smoothing * (incident + q - 2. * p));
        self.prev = [incident, p];
        self.head = (self.head + 1) & (N - 1);
    }
}

// Constant peak-gain bandpass. Each term is a hypothesis about radiation,
// not a measured impulse response of a particular violin.
struct Mode {
    a: f64,
    b: f64,
    g: f64,
    y: f64,
    z: f64,
}
impl Mode {
    fn new(rate: f64, hz: f64, q: f64, gain: f64) -> Self {
        let w = TAU * hz / rate;
        let alpha = w.sin() / (2. * q);
        let s = 1. / (1. + alpha);
        Self {
            a: 2. * w.cos() * s,
            b: (alpha - 1.) * s,
            g: gain * alpha * s,
            y: 0.,
            z: 0.,
        }
    }
    fn tick(&mut self, diff: f64) -> f64 {
        let v = self.a * self.y + self.b * self.z + self.g * diff;
        self.z = self.y;
        self.y = v;
        v
    }
}
const MODES: [(f64, f64, f64); 11] = [
    (278., 13., 0.72),
    (397., 17., 0.38),
    (458., 13., 0.72),
    (539., 14., 0.96),
    (706., 11., 0.42),
    (937., 10., 0.53),
    (1220., 9., 0.60),
    (1640., 7., 0.52),
    (2180., 6., 0.60),
    (2810., 3.0, 0.77),
    (3560., 4.0, 0.49),
];
pub struct Violin {
    bridge: Line,
    neighbours: [hljomr_bridge::Course; 3],
    finger: Line,
    bridge_time: f64,
    period: f64,
    steps: u32,
    z2: f64,
    tracking: f64,
    bow: Bow,
    slip: bool,
    seed: u32,
    rough: f64,
    modes: [Mode; MODES.len()],
    prev: [f64; 2],
}
impl Violin {
    /// Configure before rendering. Distance is measured along the string
    /// from the bridge in millimetres. Each instance plays one course.
    pub fn new(
        rate: u32,
        string: Course,
        stop: u8,
        a4: f64,
        contact_mm: f64,
    ) -> Result<Self, Error> {
        if !(44100..=96000).contains(&rate) {
            return Err(Error::Rate);
        }
        if stop > 12 || !(430.0..=450.).contains(&a4) {
            return Err(Error::Pitch);
        }
        if !(12.0..=60.).contains(&contact_mm) {
            return Err(Error::Contact);
        }
        let rate = rate as f64;
        let open = a4 * 2f64.powf((string.midi() as f64 - 69.) / 12.);
        let note = open * 2f64.powf(stop as f64 / 12.);
        // Assumed open-string tension in N. Twice the characteristic
        // impedance is 2T/c with c = 2 * open length * open frequency.
        let tension = [51., 46., 55., 72.][string as usize];
        let z2 = tension / (0.328 * open);
        let steps = if rate <= 48000. {
            4
        } else if rate <= 64000. {
            3
        } else {
            2
        };
        let r = rate * steps as f64;
        // Internal rate is bounded by 192 kHz. The 1/4-step empirical
        // phase correction is common to all courses and stops.
        let damp = 1. - 0.006 * 440. / note;
        let smooth = 0.22 * (r / 192000.).powi(2);
        let mut others = Course::ALL
            .into_iter()
            .filter(|&c| c as usize != string as usize);
        let neighbours = std::array::from_fn(|_| {
            let midi = others.next().unwrap().midi();
            hljomr_bridge::Course::new(r, a4 * 2f64.powf((midi as f64 - 69.) / 12.), 0.003)
        });
        Ok(Self {
            neighbours,
            bridge: Line::new(damp, smooth),
            finger: Line::new(damp, smooth),
            bridge_time: r / open * (contact_mm / 328.),
            period: r / note - 0.25,
            steps,
            z2,
            tracking: 1. - (-1. / (r * 0.004)).exp(),
            bow: Bow::UP,
            slip: false,
            seed: 1,
            rough: 0.,
            modes: MODES.map(|(hz, q, g)| Mode::new(rate, hz, q, g)),
            prev: [0.; 2],
        })
    }
    /// Silence the string and body immediately. Keep the physical setup.
    pub fn reset(&mut self) {
        for c in &mut self.neighbours {
            c.clear();
        }
        for line in [&mut self.bridge, &mut self.finger] {
            line.x.fill(0.);
            line.prev = [0.; 2];
            line.head = 0;
        }
        for mode in &mut self.modes {
            mode.y = 0.;
            mode.z = 0.;
        }
        self.prev = [0.; 2];
        self.bow = Bow::UP;
        self.slip = false;
        self.seed = 1;
        self.rough = 0.;
    }
    /// Fill one mono buffer without allocating. A lifted bow leaves a tail.
    pub fn render(&mut self, target: Bow, out: &mut [f32]) {
        for x in out {
            *x = self.sample(target);
        }
    }
    fn step(&mut self, target: Bow) -> f64 {
        let b = &mut self.bow;
        // Approximate a 34 ms bow acceleration and a 4 ms pressure response.
        b.speed += (4. / 34.) * self.tracking * (target.speed - b.speed);
        b.force += self.tracking * (target.force - b.force);
        b.cents += self.tracking * (target.cents - b.cents);
        // Second-order expansion for |cents| <= 70. Bow position stays fixed.
        let u = -b.cents * (std::f64::consts::LN_2 / 1200.);
        let a = self.bridge.read(self.bridge_time);
        let c = self
            .finger
            .read(self.period * (1. + u * (1. + 0.5 * u)) - self.bridge_time);
        let mismatch = b.speed - a - c;
        let limit = b.force / self.z2;
        let drive = if limit < 1e-9 {
            self.slip = false;
            0.
        } else if mismatch.abs() <= limit * if self.slip { 0.36 } else { 0.76 } {
            self.slip = false;
            mismatch
        } else {
            self.slip = true;
            self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
            self.rough += 0.15 * ((self.seed as i32 as f64 / 2147483648.) - self.rough);
            let mu = 0.16 + 0.18 / (1. + 9. * mismatch.abs()) + 0.024 * self.rough;
            (mu * limit).copysign(mismatch)
        };
        let out = c + drive;
        let mut reflected = out;
        for c in &mut self.neighbours {
            reflected = c.scatter(reflected);
        }
        self.bridge.reflect(reflected);
        self.finger.reflect(a + drive);
        self.z2 * (0.5 * (out + reflected))
    }
    /// One output sample with 2–4 internal string steps. Invalid input lifts the bow.
    pub fn sample(&mut self, mut target: Bow) -> f32 {
        if !target.speed.is_finite() || !target.force.is_finite() || !target.cents.is_finite() {
            target = Bow::UP;
        }
        target.speed = target.speed.clamp(-1., 1.);
        target.force = target.force.clamp(0., 2.);
        target.cents = target.cents.clamp(-70., 70.);
        let mut x = 0.;
        for _ in 0..self.steps {
            x += self.step(target);
        }
        x /= self.steps as f64;
        let diff = x - self.prev[1];
        self.prev = [x, self.prev[0]];
        let sum: f64 = self.modes.iter_mut().map(|m| m.tick(diff)).sum();
        (0.50 * sum) as f32
    }
}
