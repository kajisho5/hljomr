//! EXP501–800. Compute the winding and bridge coefficients at setup.
//! The hot path observes existing string velocities, with no audio table.
use super::{Bank, Live, Scale, ease};

#[derive(Default, Clone, Copy)]
pub(super) struct Design {
    pub mask: u8,
    low: f32,
    high: f32,
    shift: f64,
    width: f64,
    position: f64,
    load: f64,
}

impl Live {
    /// EXP801. Balance the observed partials without modifying the force loop.
    pub fn balance(&mut self, value: u32) -> bool {
        if value > 1 {
            return false;
        }
        if self.balance == (value != 0) {
            return true;
        }
        self.balance = value != 0;
        let (t, h, d, a) = self.environment;
        self.set_environment(t, h, d, a).is_ok()
    }

    /// Wound radiation, hammer footprint, bridge, decay, plate and case.
    pub fn reduction(&mut self, bits: u32) -> bool {
        if bits > 63 {
            return false;
        }
        if self.design.mask == bits as u8 {
            return true;
        }
        self.design = Design {
            mask: bits as u8,
            low: 0.54,
            high: 1.96,
            shift: -0.001,
            width: 0.88,
            position: 0.014,
            load: 0.90,
        };
        let (t, h, d, a) = self.environment;
        self.set_environment(t, h, d, a).is_ok()
    }

    #[cfg(feature = "motion-probe")]
    pub fn reduction_probe(&mut self, group: u8, x: f64, y: f64) {
        assert!(x.is_finite() && y.is_finite());
        let mut design = Design::default();
        match group {
            1 => {
                assert!((0.2..=1.).contains(&x) && (0.0..=4.).contains(&y));
                design.low = x as f32;
                design.high = y as f32;
            }
            2 => {
                assert!(x.abs() <= 0.01 && (0.5..=1.5).contains(&y));
                design.shift = x;
                design.width = y;
            }
            4 => {
                assert!(x.abs() <= 0.05 && (0.7..=1.3).contains(&y));
                design.position = x;
                design.load = y;
            }
            _ => panic!("unknown study"),
        }
        design.mask = group;
        self.design = design;
        let (t, h, d, a) = self.environment;
        self.set_environment(t, h, d, a).unwrap();
    }
}
impl Design {
    pub fn bridge(&self, k: &mut super::Key, g: Scale, coupling: f64) {
        if self.mask & 4 != 0 {
            // Shift the panel contact along the bridge. The new projection
            // is used for both displacement and reaction in Bank::configure.
            let m = f64::from(k.midi);
            let depth = (g.length / 2.045).sqrt();
            for (j, c) in k.contact.iter_mut().enumerate() {
                let angle = 0.58 + j as f64 * (1.12 + 0.002 * (m - 48.));
                *c = coupling
                    * (1. + (self.load - 1.) * depth)
                    * (angle + self.position * depth * j as f64).cos();
            }
        }
    }
    pub fn felt(&self, key: u8, v: f64, point: &mut f64, width: &mut f64) {
        if self.mask & 2 != 0 {
            let reach = 0.5 + 0.5 * ease((f64::from(key) - 42.) / 45.);
            *point += self.shift * reach * v;
            *width *= 1. + (self.width - 1.) * reach * v;
        }
    }
    pub fn decay(&self, k: &mut super::Key) {
        if self.mask & 1 != 0 && k.midi < 49 {
            // Wound strings retain bending energy after the prompt radiation.
            let amount = 1. - ease((f64::from(k.midi) - 30.) / 11.);
            for d in &mut k.string.damping[4..] {
                *d *= 1. - 0.35 * amount;
            }
        }
        if self.mask & 8 == 0 {
            return;
        }
        let m = f64::from(k.midi);
        let shoulder = ease((m - 74.) / 7.) * (1. - ease((m - 85.) / 9.));
        let tip = ease((m - 98.) / 8.);
        // Change the beat period without moving the centre of the pair.
        k.string.split[0] *= 1. - 0.09 * shoulder;
        k.string.damping[0] *= 1. - 0.11 * shoulder - 0.09 * tip
            + 0.11 * ease((m - 51.) / 9.) * (1. - ease((m - 63.) / 6.));
    }
    pub fn voice(&self, b: &mut Bank, key: u8, g: Scale) {
        b.winding = 0.;
        b.wound_gain = 0.;
        if self.mask & 32 != 0 {
            let tip = ease((f64::from(key) - 98.) / 9.) as f32;
            b.case_gain *= 1. + 0.36 * tip;
            b.rim_gain *= 1. + 0.34 * tip;
        }
        if self.mask & 1 != 0 && g.layers != 0 {
            // Fraction of line mass contributed by the copper helix.
            let f = 440. * 2f64.powf((f64::from(key) - 69.) / 12.);
            let density = g.tension / (2. * g.length * f).powi(2);
            let copper = 1. - 7850. * super::PI * g.core * g.core / (4. * density);
            let mix = (copper.clamp(0., 1.) * (1. - ease((f64::from(key) - 37.) / 11.))) as f32;
            b.wound_gain = b.lobe * self.high * mix;
            b.refresh_winding();
            let low = 1. - mix * (1. - self.low);
            b.lobe *= low;
            b.second *= low;
        }
    }
}

#[cfg(feature = "motion-probe")]
impl Scale {
    pub fn gauge_probe(key: u8, core: f64, pitch: f64) -> Self {
        assert!((0.9..=1.1).contains(&core) && (0.9..=1.1).contains(&pitch));
        Self::gauged(key, core, pitch)
    }
}

// Local bending is excited at hammer contact. The passive bridge still
// couples every string, including strings which have not been struck.
pub(super) fn load(gain: f32, velocity: u8) -> f32 {
    if velocity == 0 {
        return 0.;
    }
    let v = f32::from(velocity) / 115.;
    gain * (0.18 + 0.82 * v * v)
}

// Attenuate only the velocity readout. Do not attenuate the hammer,
// the bridge, or the force driving the soundboard.
pub(super) fn balance(b: &mut Bank, key: u8) {
    let k = f64::from(key);
    let bass = 1. - ease((k - 25.) / 5.);
    b.wound_gain *= 1. - 0.40 * bass as f32;
    b.refresh_winding();
    let body = ease((k - 57.) / 10.) * (1. - ease((k - 71.) / 8.));
    let shoulder = ease((k - 84.) / 6.) * (1. - ease((k - 92.) / 5.));
    let gain = (1. - 0.40 * body - 0.29 * shoulder) as f32;
    b.lobe *= gain;
    b.second *= gain;
}

// EXP1410. Apply only to E1 and only to the directly excited pickup.
// Always start from the unscaled gain, including on reconfiguration.
impl Bank {
    pub(super) fn refresh_winding(&mut self) {
        let v = self.pickup.velocity;
        self.winding = load(self.wound_gain, v);
        if self.winding_depth != 0. {
            self.winding *=
                1. - self.winding_depth * (0.32 + 0.68 * ease((f64::from(v) - 38.) / 51.) as f32);
        } else if self.trim_winding {
            self.winding *= (0.75 - 0.25 * ease((f64::from(v) - 38.) / 38.)) as f32;
        }
    }
}

impl Live {
    pub fn winding_trim(&mut self, enabled: u32) -> bool {
        if enabled > 1 {
            return false;
        }
        let b = &mut self.banks[28 - 21];
        if b.trim_winding != (enabled == 1) {
            b.trim_winding = enabled == 1;
            if b.winding != 0. {
                b.refresh_winding();
                self.packed = false;
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::live::horizon;
    fn piano(mask: u32) -> Live {
        let mut t = Live::new(48_000, 2., 1.).unwrap();
        assert!(t.registers(7) && t.study(511) && t.horizon(horizon::ALL, 36, true));
        assert!(t.resonance(1048575) && t.treble(15) && t.grand(1048575));
        assert!(t.concert(2097151) && t.action(0., 0.15, 0.25) && t.radiation(255));
        assert!(t.voicing(63) && t.afterglow(255) && t.projection(255));
        assert!(t.reduction(mask) && !t.reduction(64));
        t
    }
    fn chord(p: &mut Live) -> Vec<[f32; 3]> {
        let mut y = vec![[0.; 3]; 2601];
        for k in [28, 41, 60, 72, 83, 108] {
            assert!(p.note_on(k, 96));
        }
        p.process(&mut y);
        assert!(y.iter().flatten().all(|x| x.is_finite()));
        y
    }
    #[test]
    fn components_are_audible_and_reversible() {
        for bit in 0..6 {
            let mut p = piano(1 << bit);
            let mut q = piano(0);
            assert_ne!(chord(&mut p), chord(&mut q), "bit {bit}");
            for t in [&mut p, &mut q] {
                t.control(120, 0);
                assert!(t.reduction(0));
            }
            assert_eq!(chord(&mut p), chord(&mut q));
        }
    }
    #[test]
    fn winding_requires_direct_contact() {
        let mut p = piano(63);
        p.note_on(60, 115);
        p.process(&mut [[0.; 3]; 2200]);
        assert!(p.banks.iter().all(|b| b.winding == 0.));
        p.note_on(28, 115);
        p.process(&mut [[0.; 3]; 2200]);
        assert!(p.banks[7].winding > 0.);
        p.control(120, 0);
        assert!(p.banks.iter().all(|b| b.winding == 0.));
    }

    #[test]
    fn balance_changes_the_readout_but_keeps_string_motion() {
        let mut a = piano(63);
        let mut b = piano(63);
        assert!(b.balance(1) && !b.balance(2));
        assert_ne!(chord(&mut a), chord(&mut b));
        for (x, y) in a.banks.iter().zip(b.banks.iter()) {
            assert_eq!(x.delta, y.delta);
            assert_eq!(x.x, y.x);
        }
        a.control(120, 0);
        b.control(120, 0);
        assert!(b.balance(0));
        assert_eq!(chord(&mut a), chord(&mut b));
    }
}

#[test]
fn profile_1410_changes_only_e1_winding_and_restores_1400() {
    let mut p = Live::new(48000, 2., 1.).unwrap();
    let mut take = |id, key, velocity| {
        assert!(p.prepare_profile(id));
        assert!(p.note_on(key, velocity));
        let mut x = vec![[0.; 3]; 8192];
        p.process(&mut x);
        let gain = p.banks[7].winding;
        p.control(120, 0);
        (x, gain)
    };
    for v in [38, 76, 115] {
        let (a, original) = take(1400, 28, v);
        let (b, revised) = take(1410, 28, v);
        assert!(original > 0.);
        let target = if v == 38 { 0.75 } else { 0.5 };
        assert!((revised / original - target).abs() < 1e-6);
        assert_ne!(a, b);
        assert_eq!((a, original), take(1400, 28, v));
    }
    for key in [27, 29, 86] {
        assert_eq!(take(1400, key, 115), take(1410, key, 115));
    }
}
