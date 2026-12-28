//! EXP226–245. Geometry and force hypotheses, never sampled audio.
//! The performer scattering paths 246–249 belong to each microphone.
use super::{Key, Knock, Live, PI, Scale, ease};
#[derive(Clone, Copy, Default, PartialEq)]
pub(super) struct Voicing(u32);
impl Live {
    pub fn concert(&mut self, bits: u32) -> bool {
        if bits > 0x1fffff {
            return false;
        }
        if self.concert == Voicing(bits) {
            return true;
        }
        self.concert = Voicing(bits);
        self.wood.clear();
        let (t, h, d, a) = self.environment;
        self.set_environment(t, h, d, a).is_ok()
    }
}
impl Voicing {
    #[inline(always)]
    pub fn on(self, n: u32) -> bool {
        self.0 & (1 << (n - 226)) != 0
    }
    // EXP250 uses bit 20; experiments 246–249 operate in the mic rack.
    pub fn calibrated(self) -> bool {
        self.0 & (1 << 20) != 0
    }
    pub fn participation(self, key: u8) -> f32 {
        let k = f64::from(key);
        let t = if self.calibrated() {
            ease((k - 74.) / 14.)
        } else {
            0.
        };
        (0.35 * (1. - 0.90 * t)) as f32
    }
    fn high(key: u8) -> f64 {
        ease((f64::from(key) - 75.) / 27.)
    }
    pub fn tune(self, k: &mut Key, geom: Scale) {
        let t = Self::high(k.midi);
        if t == 0. || self.0 == 0 {
            return;
        }
        // Effective inertia of a tapered hammer crown. Keep the fundamental
        // fixed when varying end impedance and the dispersive correction.
        if self.on(226) {
            k.hammer_mass *= 1. - 0.095 * t;
        }
        let s = &mut k.string;
        if self.on(234) {
            s.split[0] *= 1. - 0.20 * t;
        }
        if self.on(235) {
            s.split[1] *= 1. + 0.24 * t;
        }
        // Smooth, register-wide changes estimated from the ff comparisons.
        // Anchor A4. Scale each squared frequency and its split together.
        let midi = f64::from(k.midi);
        let span = ease((midi - 75.) / 9.);
        let tip = ease((midi - 95.) / 11.);
        if self.calibrated() {
            let ratio = 2f64.powf((7. * span + 15. * tip) / 600.);
            for i in 0..s.w2.len() {
                s.w2[i] *= ratio;
                if i < 2 {
                    s.split[i] *= ratio;
                }
                if s.w2[i] > (2. * PI * 18000.).powi(2) {
                    s.w2[i] = 0.;
                    s.bridge[i] = 0.;
                    s.strike[i] = 0.;
                }
            }
            s.damping[0] += span * (1.15 - 0.39 * tip);
        }
        let f = s.w2[0].sqrt() / (2. * PI);
        for j in 0..s.w2.len() {
            if s.w2[j] == 0. {
                continue;
            }
            let n = (j + 1) as f64;
            let hz = s.w2[j].sqrt() / (2. * PI);
            let q = geom.rigidity * (n * n - 1.);
            if self.on(230) {
                // Slightly longer effective vibrating span towards the upper modes.
                let r = (1. - 0.006 * t * q / (1. + q)).powi(2);
                s.w2[j] *= r;
                if j < 2 {
                    s.split[j] *= r;
                }
            }
            if self.on(231) {
                s.damping[j] += t * 2.6 * q / (1. + q);
            }
            if self.on(232) {
                s.damping[j] += t * 2.1 * ((hz - f) / 6000.).max(0.).sqrt();
            }
            if self.on(233) && j == 0 {
                s.damping[j] *= 1. - 0.105 * t;
            }
            // Reciprocal bridge participation, not a post-mix equalizer.
            if self.on(236) && j == 1 {
                s.bridge[j] *= 1. + 0.13 * t;
            }
            if self.on(237) && j >= 2 {
                s.bridge[j] *= 1. - 0.23 * t * (hz / 15000.).min(1.);
            }
        }
    }
    pub fn crown(self, key: u8, v: f64, point: &mut f64, width: &mut f64, stiffness: &mut f64) {
        let t = Self::high(key);
        if self.on(227) {
            *stiffness *= 1. - t * 0.22 * (1. - v).powi(2);
        }
        if self.on(228) {
            *width *= 1. + t * 0.31 * v.sqrt();
        }
        if self.on(229) {
            *point += 0.004 * t * (1. - 0.67 * v);
        }
    }
    // The fingertip is compliant only before escapement. The hammer flies
    // freely after release. Do not perturb MIDI timing or invent velocities.
    pub fn touch(self, v: f64, age: Option<f64>) -> f64 {
        let mut gain = 1.;
        if self.on(242) {
            gain *= 1. - 0.056 * (1. - v) * (1. - v);
        }
        if self.on(243) {
            if let Some(seconds) = age {
                gain *= 1. - 0.045 * (-seconds / 0.095).exp();
            }
        }
        gain
    }
}
// Two bridge resonances, a rib and a short rail transient. Driven once
// per output sample by integrated impulses, not once per voice.
pub(super) struct Wood {
    modes: [Knock; 4],
    previous: f32,
}
impl Wood {
    pub fn new(dt: f64) -> Self {
        Self {
            modes: [
                Knock::new(dt, 1160., 0.042),
                Knock::new(dt, 2530., 0.023),
                Knock::new(dt, 4620., 0.012),
                Knock::new(dt, 540., 0.014),
            ],
            previous: 0.,
        }
    }
    pub fn clear(&mut self) {
        for m in &mut self.modes {
            m.clear()
        }
        self.previous = 0.;
    }
    pub fn sample(&mut self, p: Voicing, load: f32, rail: f32) -> f32 {
        let mut y = 0.;
        let edge = load - self.previous;
        self.previous = load;
        for (i, (force, term)) in [
            (0.045 * load, 238),
            (-0.034 * load, 239),
            (0.024 * edge, 240),
            (rail, 245),
        ]
        .into_iter()
        .enumerate()
        {
            if p.on(term) {
                let m = &mut self.modes[i];
                m.v += force;
                y += m.sample();
            }
        }
        y
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn instance() -> Live {
        let mut p = Live::new(48000, 2., 1.).unwrap();
        assert!(p.registers(7) && p.study(511) && p.horizon(super::super::horizon::ALL, 36, true));
        assert!(p.resonance(0xfffff) && p.treble(15) && p.grand(0xfffff) && p.concert(0x1fffff));
        assert!(p.action(0., 0.15, 0.25));
        p
    }
    #[test]
    fn all_keys_and_cold_restart() {
        let mut p = instance();
        let mut a = vec![[0.; 3]; 8000];
        let mut b = a.clone();
        for y in [&mut a, &mut b] {
            for k in 21..=108 {
                p.note_on(k, 120);
            }
            p.process(y);
            assert!(y.iter().flatten().any(|x| x.abs() > 1e-6));
            assert!(y.iter().flatten().all(|x| x.is_finite() && x.abs() < 2.));
            p.reset();
        }
        assert_eq!(a, b);
    }
    #[test]
    fn chunk_lengths_and_cached_strikes_preserve_motion() {
        let mut p = instance();
        let mut q = instance();
        let mut a = vec![[0.; 3]; 3903];
        let mut b = a.clone();
        for (index, v) in [38, 38, 115, 115, 115].into_iter().enumerate() {
            // Recalculate every strike on the comparison instrument.
            for s in &mut q.strikes {
                s.last_shape = None;
            }
            for live in [&mut p, &mut q] {
                if index == 2 {
                    live.control(67, 60);
                }
                if index == 4 {
                    assert!(live.set_environment(18., 40., 12., 442).is_ok());
                }
                live.control(64, 127);
                for k in [21, 33, 40, 48, 53, 54, 64, 69, 85, 96, 103, 108] {
                    live.note_on(k, v);
                }
            }
            p.process(&mut a);
            for block in b.chunks_mut(17) {
                q.process(block);
            }
            assert_eq!(a, b);
        }
    }
}
