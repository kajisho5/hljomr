//! Two reduced string-termination ports on the same frame.
//! The generalized displacement at a key is the panel projection plus
//! one end displacement. Its conjugate force is the same corrected
//! reaction used by the bridge. No second acoustic output is mixed in.
use super::{Live, PI};

#[derive(Default)]
pub(super) struct Support {
    pub mask: u8,
    pub position: [f32; 2],
    x: [f64; 6],
    delta: [f64; 6],
    spring: [f64; 6],
    drag: [f64; 6],
    gain: [[f64; 6]; 2],
    dt2: f64,
    #[cfg(feature = "decay-probe")]
    trial: Option<[f64; 4]>,
}

impl Support {
    pub fn clear(&mut self) {
        self.position = [0.; 2];
        self.x = [0.; 6];
        self.delta = [0.; 6];
    }
    pub fn tune(&mut self, dt: f64, link: f64) {
        // Two sets of local resonances with small, signed cross participation.
        // Unit modal masses. The six frequencies are hypotheses, not measured.
        let levels = [0.08, 0.09, 1., 1.];
        #[cfg(feature = "decay-probe")]
        let levels = self.trial.unwrap_or(levels);
        self.dt2 = dt * dt;
        let modes = [375., 805., 1560., 2350., 3135., 4710.];
        #[cfg(feature = "decay-probe")]
        let modes = if self.mask == 3 && self.trial.is_some() {
            [342., 713., 1370., 2095., 3280., 4860.]
        } else {
            modes
        };
        for (i, f) in modes.into_iter().enumerate() {
            let w = 2. * PI * f;
            self.spring[i] = 4. * (w * dt * 0.5).sin().powi(2);
            self.drag[i] = 1. / (1. + dt * w / 32.);
            for (j, shape) in [
                [1., -0.75, 0.52, 0.18, -0.12, 0.07],
                [0.14, 0.21, -0.26, 1., -0.84, 0.58],
            ]
            .iter()
            .enumerate()
            {
                self.gain[j][i] = if self.mask & (1 << j) != 0 {
                    shape[i] * levels[j] * link
                } else {
                    0.
                };
            }
        }
    }
    fn testing(&self) -> bool {
        #[cfg(feature = "decay-probe")]
        if self.trial.is_some() {
            return true;
        }
        false
    }
    pub fn transfer(&self, k: &mut super::Key) {
        if self.mask & 4 == 0 || k.midi < 77 {
            return;
        }
        let level = match k.midi {
            78 => 0.82,
            86 => 0.46,
            87 => 0.86,
            96 => 0.85,
            _ => 1.,
        };
        let loss = 1.;
        #[cfg(feature = "decay-probe")]
        let (level, loss) = self.trial.map(|x| (x[2], x[3])).unwrap_or((level, loss));
        k.string.bridge[1] *= level;
        k.string.damping[1] *= loss;
        // Share some of the pre-existing loss with the new support.
        if k.midi >= 95 && self.mask & 2 != 0 && !self.testing() {
            k.string.damping[0] *= 0.98;
        }
    }
    // Calibrate the excitation separately from the fixed, reciprocal bridge.
    // Rebuild from the unscaled hammer shape whenever velocity changes.
    pub fn excitation(&self, key: u8, v: u8) -> f64 {
        if self.mask & 4 == 0 {
            return 1.;
        }
        #[cfg(feature = "decay-probe")]
        if self.trial.is_some() {
            return 1.;
        }
        let (p, m, f) = match key {
            82 => (0.6, 0.55, 1.),
            83 | 84 => (1., 0.5, 0.68),
            86 => (0.95, 1.32, 1.36),
            87 => (0.75, 0.48, 1.),
            90 | 92 => (1., 0.54, 0.85),
            93 | 94 => (1.1, 0.68, 1.),
            96 => (0.9, 0.58, 1.),
            _ => return 1.,
        };
        let v = f64::from(v);
        m + (p - m) * (1. - super::ease((v - 38.) / 38.)) + (f - m) * super::ease((v - 76.) / 39.)
    }
    #[inline]
    pub fn advance(&mut self, loads: [f32; 2]) {
        let mut pos = [0.; 2];
        for i in 0..6 {
            let f = self.gain[0][i] * f64::from(loads[0]) + self.gain[1][i] * f64::from(loads[1]);
            self.delta[i] =
                (self.delta[i] + self.dt2 * f - self.spring[i] * self.x[i]) * self.drag[i];
            self.x[i] += self.delta[i];
            pos[0] += self.gain[0][i] * self.x[i];
            pos[1] += self.gain[1][i] * self.x[i];
        }
        self.position = pos.map(|x| x as f32);
    }
}
impl Live {
    pub fn frame(&mut self, mask: u32) -> bool {
        if mask > 7 {
            return false;
        }
        if self.support.mask == mask as u8 {
            return true;
        }
        self.support.mask = mask as u8;
        self.support.clear();
        let (t, h, d, a) = self.environment;
        self.set_environment(t, h, d, a).is_ok()
    }
    #[cfg(feature = "decay-probe")]
    pub fn frame_probe(&mut self, a: f64, c: f64, upper: f64, loss: f64) -> bool {
        let v = [a, c, upper, loss];
        if !v.into_iter().all(|x| (0.0..=3.).contains(&x)) {
            return false;
        }
        self.support.trial = Some(v);
        self.support.clear();
        let (t, h, d, p) = self.environment;
        self.set_environment(t, h, d, p).is_ok()
    }
}
#[cfg(test)]
mod tests {
    #[test]
    fn frame_impulses_are_reciprocal_and_decay() {
        for rate in [32000, 48000, 96000] {
            let make = |mask| {
                let mut s = Support {
                    mask,
                    ..Default::default()
                };
                s.tune(1. / f64::from(rate), 1.);
                s
            };
            let (mut a, mut b, mut isolated) = (make(3), make(3), make(1));
            a.advance([1., 0.]);
            b.advance([0., 1.]);
            isolated.advance([0., 1.]);
            assert_eq!(isolated.position, [0.; 2]);
            let mut peak = 0f32;
            for _ in 0..rate {
                let x = a.position[1];
                peak = peak.max(x.abs());
                assert!((x - b.position[0]).abs() < 1e-12);
                a.advance([0.; 2]);
                b.advance([0.; 2]);
            }
            assert!(peak > 0. && a.position[1].abs() < peak * 1e-6);
        }
    }
    #[test]
    fn repeated_strikes_do_not_compound_frame_settings() {
        let mut p = Live::new(48000, 2., 1.).unwrap();
        assert!(p.prepare_profile(1200) && !p.frame(8));
        let mut strike = |v| {
            assert!(p.note_on(86, v));
            let s = &p.piano.keys[65].string;
            (s.strike[1], s.bridge[1], s.damping[1])
        };
        let orig = strike(76);
        for v in [38, 115, 76, 76] {
            let s = strike(v);
            assert_eq!((s.1, s.2), (orig.1, orig.2));
            if v == 76 {
                assert_eq!(s, orig);
            }
        }
    }
    use super::*;
    #[test]
    fn coupled_profile_resets_and_restores_the_previous_model() {
        let mut p = Live::new(48000, 2., 1.).unwrap();
        let mut out = vec![[0.; 3]; 16000];
        let mut take = |p: &mut Live, model| {
            p.reset();
            assert!(p.prepare_profile(model));
            assert!(p.note_on(69, 76) && p.note_on(86, 115));
            p.process(&mut out);
            assert!(out.iter().flatten().all(|s| s.is_finite()));
            out.clone()
        };
        let a = take(&mut p, 1100);
        let b = take(&mut p, 1200);
        assert_ne!(a, b);
        assert_eq!(a, take(&mut p, 1100));
        p.control(120, 0);
        p.process(&mut out);
        assert!(out.iter().flatten().all(|x| *x == 0.));
    }
}

// Silent depression for sympathetic-resonance measurements on a fresh piano.
#[cfg(feature = "decay-probe")]
impl Live {
    pub fn hold_receiver(&mut self, key: u8) -> bool {
        if !(21..=108).contains(&key) {
            return false;
        }
        self.packed = false;
        self.piano.keys[usize::from(key - 21)].held = true;
        true
    }
    pub fn receiver_motion(&self, key: u8) -> f64 {
        if !(21..=108).contains(&key) {
            return f64::NAN;
        }
        self.banks[usize::from(key - 21)]
            .delta
            .iter()
            .map(|d| (f64::from(*d) / self.dt).powi(2))
            .sum()
    }
}
