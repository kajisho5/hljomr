//! EXP451–500. Spatial projection of the bridge, case and hammer load.
use super::{Bank, Knock, Live, PI, ease};

impl Live {
    /// Bits 0..7: low and middle panel loss, local and lateral bridge
    /// response, prompt decay, rim pair, rail and board impact.
    pub fn projection(&mut self, bits: u32) -> bool {
        let Ok(mask) = u8::try_from(bits) else {
            return false;
        };
        if self.projection.mask == mask {
            return true;
        }
        self.projection = Projection::new(self.dt);
        self.projection.mask = mask;
        self.chassis.loss = mask & 3;
        let (t, h, d, a) = self.environment;
        self.set_environment(t, h, d, a).is_ok()
    }
}

pub(super) struct Projection {
    pub mask: u8,
    excitation: [f32; 2],
    decay: f32,
    smooth: f32,
    amount: f32,
    mode: [f32; 3],
    x: [f32; 2],
    v: [f32; 2],
    rail: Knock,
    case: Knock,
    counter: Knock,
}
impl Projection {
    pub fn new(dt: f64) -> Self {
        Self {
            mask: 0,
            excitation: [0.; 2],
            decay: (-dt / 0.85).exp() as f32,
            smooth: (1. - (-dt / 0.002).exp()) as f32,
            amount: 0.,
            mode: [0.; 3],
            x: [0.; 2],
            v: [0.; 2],
            rail: Knock::new(dt, 1640., 0.0025),
            case: Knock::new(dt, 189., 0.74),
            counter: Knock::new(dt, 190., 0.49),
        }
    }
    pub fn clear(&mut self) {
        self.excitation = [0.; 2];
        self.amount = 0.;
        self.x = [0.; 2];
        self.v = [0.; 2];
        self.rail.clear();
        self.case.clear();
        self.counter.clear();
    }
    // The bridge response differs for a directly struck short string
    // and the same frequency reached by sympathetic vibration. Keep the
    // fundamental path open during octave chords, in either strike order.
    pub fn strike(&mut self, key: u8) {
        if self.mask & 12 == 0 {
            return;
        }
        for (x, center) in self.excitation.iter_mut().zip([86., 98.]) {
            *x = x.max(2. * ease(1. - (f64::from(key) - center).abs() / 2.5) as f32);
        }
    }
    pub fn tune(&mut self, dt: f64, scale: f64) {
        // Velocity response of a damped bridge mode, bilinear transform.
        let omega = 2. * PI * 2372. * scale * dt;
        let a = omega.sin() / 52.;
        self.mode = [
            a / (1. + a),
            2. * omega.cos() / (1. + a),
            (a - 1.) / (1. + a),
        ]
        .map(|v| v as f32);
    }
    pub fn configure(&self, b: &mut Bank, m: f64, dt: f64) {
        let tip = ease((m - 99.) / 8.);
        if self.mask & 16 != 0 {
            b.bloom.prompt -= (0.70 * tip) as f32;
            b.bloom.rest -= (0.60 * tip) as f32;
            b.bloom.body += (1.34 * tip) as f32;
            b.bloom.slow = (-dt / (0.119 - 0.055 * tip)).exp() as f32;
            b.bloom.clear();
        }
        b.rail_gain = b.crown_gain * (1. - ease((m - 83.) / 15.)) as f32;
        if self.mask & 32 != 0 {
            b.rim_gain *= (1. - 0.22 * tip) as f32;
        }
        b.case_gain = b.rim_gain * tip as f32;
    }
    pub fn emit(&mut self, y: &mut [f32; 3], rail: f32, case: f32) {
        if self.mask & 12 != 0 {
            let [a, b, c] = self.mode;
            let bridge = y[1];
            let [low, high] = self.excitation;
            self.amount += (low.min(1.) * (1. - high.min(1.)) - self.amount) * self.smooth;
            self.excitation = [low, high].map(|x| if x > 1e-9 { x * self.decay } else { 0. });
            let band = a * (bridge - self.x[1]) + b * self.v[0] + c * self.v[1];
            self.x = [bridge, self.x[0]];
            self.v = [band, self.v[0]];
            let band = band * self.amount;
            if self.mask & 4 != 0 {
                y[1] -= 0.48 * band;
            }
            if self.mask & 8 != 0 {
                y[0] += 0.58 * band;
                y[2] -= 1.08 * band;
            }
        }
        if self.mask & 32 != 0 {
            // The near-degenerate pair projects with opposite signs.
            // Its differential component cancels in a mono sum here.
            self.case.v -= 0.0027 * case;
            self.counter.v += 0.0029 * case;
            let rim = self.case.sample();
            let difference = 1.9 * (rim + self.counter.sample());
            y[1] -= difference;
            y[2] += rim + difference;
        }
        if self.mask & 192 != 0 {
            self.rail.v += 4.4 * rail;
            let impact = self.rail.sample();
            if self.mask & 64 != 0 {
                y[0] += impact;
            }
            if self.mask & 128 != 0 {
                y[2] -= 0.58 * impact;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::live::horizon;

    fn piano(bits: u32) -> Live {
        let mut p = Live::new(48000, 2., 1.).unwrap();
        assert!(p.registers(7) && p.study(511) && p.horizon(horizon::ALL, 36, true));
        assert!(p.resonance(1048575) && p.treble(15) && p.grand(1048575));
        assert!(p.concert(2097151) && p.radiation(255) && p.action(0., 0.15, 0.25));
        assert!(p.voicing(63) && p.afterglow(255));
        assert!(p.projection(bits) && !p.projection(256));
        p
    }
    fn play(p: &mut Live, key: u8) -> Vec<[f32; 3]> {
        assert!(p.note_on(key, 115));
        let mut y = vec![[0.; 3]; 4096];
        p.process(&mut y);
        assert!(y.iter().flatten().all(|v| v.is_finite()));
        y
    }

    #[test]
    fn release_and_restore_each_radiator() {
        for (bit, key) in [34, 52, 86, 86, 108, 108, 90, 90].into_iter().enumerate() {
            let mut p = piano(1 << bit);
            let mut q = piano(0);
            assert_ne!(play(&mut p, key), play(&mut q, key), "bit {bit}");
            for t in [&mut p, &mut q] {
                t.control(120, 0);
                assert!(t.projection(0));
            }
            assert_eq!(play(&mut p, key), play(&mut q, key));
        }
    }

    #[test]
    fn octave_keeps_the_upper_fundamental() {
        for (a, b) in [(86, 98), (98, 86), (98, 98)] {
            let mut p = piano(255);
            let mut q = piano(255 ^ 12);
            for t in [&mut p, &mut q] {
                t.set_environment(22., 60., 4., 442).unwrap();
                assert!(t.note_on(a, 115));
            }
            assert_eq!(play(&mut p, b), play(&mut q, b));
        }
    }
}
