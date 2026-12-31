// Bow-point scattering of two velocity waves. See EXP-VLN-001.
struct Line {
    data: Vec<f64>,
    i: usize,
    fraction: f64,
    prev: f64,
    loss: f64,
}
impl Line {
    fn new(delay: f64, loss: f64) -> Self {
        let d = (delay - 0.25).max(2.);
        Self {
            data: vec![0.; d.floor() as usize + 1],
            i: 0,
            fraction: d.fract(),
            prev: 0.,
            loss,
        }
    }
    fn read(&self) -> f64 {
        let j = if self.i + 1 == self.data.len() {
            0
        } else {
            self.i + 1
        };
        self.data[j] + self.fraction * (self.data[self.i] - self.data[j])
    }
    fn write(&mut self, v: f64) {
        self.data[self.i] = -self.loss * (0.75 * v + 0.25 * self.prev);
        self.prev = v;
        self.i += 1;
        if self.i == self.data.len() {
            self.i = 0;
        }
    }
}
pub(super) struct StringPair {
    a: Line,
    b: Line,
    returns: Vec<hljomr_bridge::Course>,
    load: f64,
    speed: f64,
    force: f64,
    slip: bool,
    track: f64,
}
impl StringPair {
    pub fn new(rate: f64, hz: f64, point: f64, load: f64, open: &[u8]) -> Self {
        let period = rate * 2. / hz;
        let loss = (-2.4 / hz).exp();
        // Assume the highest course no higher than the requested note.
        let fundamental = |n: u8| 440. * 2f64.powf((n as f64 - 69.) / 12.);
        let active = open
            .iter()
            .rposition(|&m| fundamental(m) <= hz)
            .unwrap_or(0);
        let returns = open
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != active)
            .map(|(_, &m)| hljomr_bridge::Course::new(2. * rate, fundamental(m), 0.23))
            .collect();
        Self {
            a: Line::new(period * point, loss),
            b: Line::new(period * (1. - point), loss),
            returns,
            load,
            speed: 0.,
            force: 0.,
            slip: false,
            track: 1. / (0.008 * rate * 2.),
        }
    }
    pub fn tick(&mut self, on: bool, touch: f64, noise: f64) -> f64 {
        let target = if on { touch } else { 0. };
        let mut raw = 0.;
        for _ in 0..2 {
            self.force += self.track * (self.load * target - self.force);
            self.speed += self.track * (0.44 * target - self.speed) * 0.32;
            let a = self.a.read();
            let b = self.b.read();
            let dv = self.speed - a - b;
            self.slip = dv.abs() > self.force * if self.slip { 0.36 } else { 0.76 };
            let force = if self.slip {
                self.force * (0.16 + 0.18 / (1. + 9. * dv.abs()) + 0.02 * noise) * dv.signum()
            } else {
                dv
            };
            let mut reflected = b + force;
            for string in &mut self.returns {
                reflected = string.scatter(reflected);
            }
            self.a.write(reflected);
            self.b.write(a + force);
            raw += 0.5 * (b + force + reflected);
        }
        raw * 0.5
    }
}
