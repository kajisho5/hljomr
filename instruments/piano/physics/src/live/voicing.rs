//! EXP351–400. Readout of the bridge and the prompt / lingering components.
//! Only the modal loss experiments change the motion of the strings.
use super::{Bank, Key, Live, ease};

impl Live {
    pub fn voicing(&mut self, bits: u32) -> bool {
        if bits > 63 {
            return false;
        }
        if self.voicing == bits as u8 {
            return true;
        }
        self.voicing = bits as u8;
        let (t, h, d, a) = self.environment;
        self.set_environment(t, h, d, a).is_ok()
    }
}

fn window(k: f64, lo: f64, rise: f64, hi: f64, fall: f64) -> f64 {
    ease((k - lo) / rise) * (1. - ease((k - hi) / fall))
}
pub(super) fn damp(mask: u8, k: &mut Key) {
    let m = f64::from(k.midi);
    let d = &mut k.string.damping;
    if mask & 8 != 0 {
        let middle = window(m, 43., 12., 59., 10.);
        d[1] *= 1. + 0.24 * middle;
        for x in &mut d[2..6] {
            *x *= 1. + 0.21 * middle;
        }
    }
    if mask & 16 != 0 {
        let tip = ease((m - 88.) / 17.);
        let band = window(m, 57., 12., 82., 10.);
        let upper = ease((m - 85.) / 11.);
        d[0] *= 1. - 0.32 * band - 0.09 * upper - 0.10 * tip;
        d[1] *= 1. - 0.31 * band - 0.31 * tip;
    }
}

pub(super) fn project(mask: u8, b: &mut Bank, key: u8, dt: f64) {
    let k = f64::from(key);
    if mask & 1 != 0 {
        // A small board is inefficient at wavelengths much longer than its
        // width. Change the observation, leaving the bridge reaction intact.
        let low = (1. - ease((k - 32.) / 11.)) as f32;
        let waist = window(k, 32., 10., 43., 8.) as f32;
        let fundamental = 1. - 0.68 * low;
        b.radiation *= fundamental;
        b.second *= (1. - 0.05 * low - 0.36 * waist) / fundamental;
        b.lobe *= 1. + 0.60 * low + 0.80 * waist;
        b.scale *= 1. - 0.64 * low;
    }
    if mask & 2 != 0 {
        let middle = window(k, 44., 10., 60., 9.) as f32;
        let fundamental = 1. - 0.20 * middle;
        b.radiation *= fundamental;
        b.second /= fundamental;
        b.lobe *= 1. + 0.54 * middle;
    }
    if mask & 4 != 0 {
        // Avoid a deep notch at the handover from steel to short strings.
        let neck = window(k, 77., 7., 85., 5.) as f32;
        let high = window(k, 85., 7., 94., 6.) as f32;
        b.second *= 1. + 1.19 * high - 0.29 * neck;
        b.scale *= 1. - 0.26 * neck;
    }
    b.bloom.configure(mask, k, dt);
}

// Two time constants approximate the faster vertical and slower horizontal
// polarization at the bridge. This is an observation model, not a new force.
#[derive(Default)]
pub(super) struct Bloom {
    pub(super) study: f32,
    pub(super) lower: f32,
    pub(super) reference: f32,
    pub(super) prompt: f32,
    pub(super) body: f32,
    pub(super) rest: f32,
    pub(super) fast: f32,
    pub(super) slow: f32,
    pub(super) a: f32,
    pub(super) b: f32,
    pub(super) level: f32,
    pub(super) smooth: f32,
}
impl Bloom {
    // Register-wide fits, not per-note measurements. Avoid a gain jump on
    // repeated notes by driving a separate 0.8 ms follower.
    fn configure(&mut self, mask: u8, k: f64, dt: f64) {
        let active = mask & 32 != 0;
        let mid = window(k, 55., 14., 82., 11.);
        let high = ease((k - 77.) / 17.);
        let tip = ease((k - 94.) / 7.);
        let hard = ease((k - 80.) / 12.);
        self.rest = if active {
            (1. - 0.40 * mid - 0.25 * high) as f32
        } else {
            1.
        };
        self.prompt = if active {
            (-0.49 * (1. - hard) + 0.67 * hard + 2.05 * tip) as f32
        } else {
            0.
        };
        self.body = if active {
            (1.12 * mid + 0.58 * high) as f32
        } else {
            0.
        };
        self.fast = (-dt / 0.016).exp() as f32;
        self.slow = (-dt / 0.119).exp() as f32;
        self.smooth = (1. - (-dt / 0.0008).exp()) as f32;
        self.clear();
    }
    pub fn clear(&mut self) {
        if self.study > 0. {
            self.rest = self.reference;
        }
        self.level = self.rest;
        self.a = 0.;
        self.b = 0.;
    }
    pub fn excite(&mut self, velocity: u8) {
        let strike = ease((f64::from(velocity) - 25.) / 85.) as f32;
        self.a = self.prompt * (0.48 + 0.52 * strike);
        self.b = self.body * (0.66 + 0.34 * strike);
        if self.study > 0. {
            let soft = 1. - ease((f64::from(velocity) - 35.) / 41.) as f32;
            let loud = ease((f64::from(velocity) - 76.) / 41.) as f32;
            // Rebuild from the configured reference on every strike.
            self.rest = self.reference * (1. - self.study * (0.26 * soft + 0.09 * loud));
            self.b *= 1. + self.study * (1.45 * loud - 0.28 * soft);
            self.b += self.lower * (0.31 * loud - 0.055 * soft);
        }
    }
    #[inline(always)]
    pub fn read(&mut self) -> f32 {
        self.level += (self.rest + self.a + self.b - self.level) * self.smooth;
        self.a *= self.fast;
        self.b *= self.slow;
        self.level
    }
}
