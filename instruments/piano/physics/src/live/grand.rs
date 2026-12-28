//! EXP161–200. Optional concert-scale voicing and dense contact kernel.
use super::Live;

impl Live {
    pub fn grand(&mut self, bits: u32) -> bool {
        if bits > 0xfffff {
            return false;
        }
        if self.study_mask == bits {
            return true;
        }
        self.study_mask = bits;
        let (t, h, d, a) = self.environment;
        self.set_environment(t, h, d, a).is_ok()
    }
}

// g^2.45 on a positive compression in metres. Split the significand
// into 32 intervals and expand about the exact left endpoint. Outside
// the covered range retain the power function. No mutable lookup state.
#[inline(always)]
pub(super) fn compression(g: f64) -> f64 {
    let bits = g.to_bits();
    let index = ((bits >> 47) as usize).wrapping_sub((1023 - 28) * 32);
    if index >= BASE.len() {
        return g.powf(2.45);
    }
    let (c, k) = BASE[index];
    let x = g * c - 1.;
    k * (1.
        + x * (2.45
            + x * (1.77625
                + x * (0.2664375
                    + x * (-0.03663515625
                        + x * (0.0113568984375
                            + x * (-0.0048266818359375 + x * 0.002447817216796875)))))))
}

// Generate g^2.45 as g² times the ninth power of the twentieth root.
// Start at one. The covered range needs no run-time normalization.
const fn table() -> [(f64, f64); 768] {
    let mut a = [(0., 0.); 768];
    let mut i = 0;
    while i < a.len() {
        let g = f64::from_bits(((i + (1023 - 28) * 32) as u64) << 47);
        let mut r = 1.;
        let mut j = 0;
        while j < 32 {
            let r2 = r * r;
            let r4 = r2 * r2;
            let r8 = r4 * r4;
            r = (19. * r + g / (r8 * r8 * r2 * r)) / 20.;
            j += 1;
        }
        let r2 = r * r;
        let r4 = r2 * r2;
        a[i] = (1. / g, g * g * r4 * r4 * r);
        i += 1;
    }
    a
}
static BASE: [(f64, f64); 768] = table();

use super::{Bank, K, Key, Scale, ease};

/// Bits 0..18 correspond to 181..199. Bit 19 selects only the faster
/// compression evaluation and can be compared with the same voicing.
#[derive(Clone, Copy, Default)]
pub(super) struct Profile(pub u32);
impl Profile {
    #[inline(always)]
    pub fn on(self, n: u32) -> bool {
        self.0 & (1 << (n - 181)) != 0
    }
    pub fn high(key: u8) -> f64 {
        ease((f64::from(key) - 73.) / 26.)
    }

    pub fn tune(self, k: &mut Key, scale: Scale, b: &mut Bank) {
        let t = Self::high(k.midi);
        let mid = super::resonance::middle(f64::from(k.midi));
        let s = &mut k.string;
        // Relaxation and unloading losses are distinct terms. They act on
        // the same gap trajectory in both dense chords and individual notes.
        b.felt_seconds = 0.00017 * if self.on(184) { 1. - 0.43 * t } else { 1. };
        b.unloading = 0.84 - if self.on(185) { 0.066 * t } else { 0. };
        b.exchange = if self.on(194) {
            t as f32 * 0.000018
        } else {
            0.
        };
        for j in 0..K {
            if s.w2[j] == 0. {
                continue;
            }
            let n = (j + 1) as f64;
            if self.on(186) && j == 1 {
                // The same bridge coefficient must be used on both paths.
                s.bridge[j] *= 1. + 0.22 * t;
            }
            if self.on(187) && j > 0 {
                // A small additional bending length at a compliant termination.
                // Anchor the fundamental; use the new frequency for both halves.
                let q = scale.rigidity * n * n;
                let r = (1. - 0.013 * t * q / (1. + q)).powi(2);
                s.w2[j] *= r;
                if j == 1 {
                    s.split[j] *= r;
                }
            }
            if self.on(188) && j > 0 {
                // Faster loss of upper partials than of the fundamental.
                s.damping[j] += t * 1.4 * (n - 1.).sqrt();
            }
            if self.on(192) && j == 1 {
                s.split[j] *= 1. - 0.32 * t;
            }
            if self.on(198) && j == 1 {
                s.damping[j] += 0.38 * mid;
            }
            if self.on(199) && scale.layers > 0 {
                let winding = scale.outer / scale.core - 1.;
                s.damping[j] += 0.024 * winding * n.sqrt();
            }
        }
    }
    pub fn strike(
        self,
        k: u8,
        v: f64,
        wear: f32,
        point: &mut f64,
        width: &mut f64,
        stiffness: &mut f64,
    ) {
        let t = Self::high(k);
        if self.on(181) {
            *stiffness *= 1. + t * (0.35 * v * v - 0.16);
        }
        if self.on(182) {
            *width *= 1. + t * (0.23 + 0.30 * wear as f64 - 0.39 * v);
        }
        if self.on(183) {
            *point -= t * 0.010 * (0.45 + 0.55 * v);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn compression_is_continuous_at_bin_edges() {
        let mut last = 0.;
        for j in 0..=80000 {
            let g = 2f64.powf(-32. + j as f64 / 2500.);
            let x = compression(g);
            assert!(x >= last && (x / g.powf(2.45) - 1.).abs() < 3e-13);
            last = x;
        }
        for j in 0..=BASE.len() {
            let index = ((j + (1023 - 28) * 32) as u64) << 47;
            for bits in [index - 1, index, index + 1] {
                let g = f64::from_bits(bits);
                assert!((compression(g) / g.powf(2.45) - 1.).abs() < 3e-13);
            }
        }
    }
}
