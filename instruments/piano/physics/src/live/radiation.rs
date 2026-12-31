//! Register-dependent observation. The projection onto the shared panel
//! and the force returning from that panel are deliberately unchanged.
use super::{Bank, Key, Live, ease};

impl Live {
    pub fn radiation(&mut self, bits: u32) -> bool {
        let Ok(mask) = u8::try_from(bits) else {
            return false;
        };
        if self.radiation == mask {
            return true;
        }
        self.radiation = mask;
        let (t, h, d, a) = self.environment;
        self.set_environment(t, h, d, a).is_ok()
    }
}

pub(super) fn decay(mask: u8, k: &mut Key) {
    let key = f64::from(k.midi);
    if mask & 16 != 0 {
        let wound = 1. - ease((key - 34.) / 22.);
        k.string.damping[0] *= 1. - 0.55 * wound;
    }
    if mask & 32 != 0 {
        // Cross the bridge break gradually. Keep the original A4 pitch.
        let body = ease((key - 42.) / 14.) * (1. - ease((key - 55.) / 7.));
        let neck = ease((key - 58.) / 8.) * (1. - ease((key - 64.) / 5.));
        k.string.damping[0] *= 1. - 0.24 * body + 0.27 * neck;
    }
    if mask & 8 != 0 {
        let t = ease((f64::from(k.midi) - 82.) / 14.);
        // Retain a quieter, longer second partial on the short strings.
        k.string.damping[1] *= 1. - 0.67 * t;
        k.string.damping[0] += 0.30 * t;
    }
}

pub(super) fn observe(mask: u8, b: &mut Bank, key: u8, voicing: u8, dt: f64, afterglow: u8) {
    let k = f64::from(key);
    let high = ease((k - 74.) / 13.) as f32;
    let tip = ease((k - 96.) / 12.) as f32;
    b.pickup.range = if mask & 1 != 0 {
        high * (0.918 + 0.063 * ease((k - 93.) / 7.) as f32 - 0.089 * ease((k - 100.) / 8.) as f32)
    } else {
        0.
    };
    if mask & 2 != 0 {
        b.second *= 1. - high * (0.74 - 0.10 * tip);
    }
    if mask & 4 != 0 {
        b.side.short_segments(1. - 0.79 * high);
        b.course.short_segment(1. - 0.79 * high);
    }
    let bass = 1. - ease((k - 42.) / 12.) as f32;
    let middle = (1. - bass) * (1. - ease((k - 64.) / 9.) as f32);
    let low = if mask & 16 != 0 { bass } else { 0. };
    let mid = if mask & 32 != 0 { middle } else { 0. };
    // The low-frequency radiation resistance of the board falls before the
    // first panel modes. Measure velocity in the existing coordinates.
    let deep = 1. - ease((k - 30.) / 16.) as f32;
    let floor = 0.265 - 0.252 * deep;
    let mix = 1. - (1. - floor) * low - 0.695 * mid;
    b.second = (b.second + 0.38 * low + 0.68 * mid) / mix;
    b.radiation *= mix;
    let projection = if mask & 64 != 0 { bass + middle } else { 0. };
    b.lobe = (b.radiation / mix) * projection * (0.67 + 0.18 * deep);
    if mask & 128 != 0 {
        // Reduce the bypass around the low-frequency roll-off and the
        // progressively less efficient high orders of the middle strings.
        b.scale *= 1. - 0.955 * deep - 0.55 * middle;
    }
    super::voicing::project(voicing, b, key, dt);
    super::afterglow::project(afterglow, b, key);
    b.pickup.base = b.scale;
    b.pickup.reset_scale(&mut b.scale);
}

// Load-dependent balance between direct string motion and the bridge.
// Interpolate the coefficient, never the rendered audio. Repeated strikes
// at the same level require no further changes.
#[derive(Default)]
pub(super) struct Pickup {
    pub(super) study: f32,
    pub(super) colour: f32,
    pub(super) quiet: f32,
    base: f32,
    range: f32,
    pub(super) velocity: u8,
    goal: f32,
    step: f32,
    pub(super) left: u16,
}
impl Pickup {
    fn target(&self) -> f32 {
        let force = ease((f64::from(self.velocity) - 30.) / 48.) as f32;
        let strong = ease((f64::from(self.velocity) - 68.) / 48.) as f32;
        let bridge = 1. + self.study * (0.22 + (1.45 + self.colour) * strong);
        bridge * self.base * (1. - self.range * (0.12 + 0.88 * force)) * (1. - self.quiet * (1. - force))
    }
    fn reset_scale(&mut self, scale: &mut f32) {
        self.goal = self.target();
        *scale = self.goal;
        self.left = 0;
    }
    pub fn clear(&mut self, scale: &mut f32) {
        self.velocity = 0;
        self.reset_scale(scale);
    }
    pub fn strike(&mut self, v: u8, dt: f64, scale: &mut f32) {
        if self.velocity == v {
            return;
        }
        let first = self.velocity == 0;
        self.velocity = v;
        if self.study == 0. && self.range == 0. && self.quiet == 0. {
            return;
        }
        if first {
            self.reset_scale(scale);
            return;
        }
        self.goal = self.target();
        self.left = (0.003 / dt).ceil() as u16;
        self.step = (self.goal - *scale) / f32::from(self.left);
    }
    #[inline(always)]
    pub fn advance(&mut self, scale: &mut f32) {
        if self.left != 0 {
            self.left -= 1;
            *scale = if self.left == 0 {
                self.goal
            } else {
                *scale + self.step
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn instrument() -> Live {
        let mut p = Live::new(48000, 2., 1.).unwrap();
        assert!(p.registers(7) && p.study(511) && p.horizon(super::super::horizon::ALL, 36, true));
        assert!(p.resonance(1048575) && p.treble(15) && p.grand(1048575));
        assert!(p.concert(2097151) && p.action(0., 0.15, 0.25));
        p
    }

    #[test]
    fn projection_does_not_change_bridge_reaction_or_accumulate() {
        let mut p = instrument();
        let baseline = p
            .banks
            .iter()
            .map(|b| {
                (
                    b.bridge,
                    b.contact,
                    b.correction,
                    b.radiation,
                    b.scale,
                    b.second,
                )
            })
            .collect::<Vec<_>>();
        for mask in [255, 15, 240, 64, 0] {
            assert!(p.radiation(mask));
            assert!(!p.radiation(256));
            assert_eq!(p.radiation, u8::try_from(mask).unwrap());
            for (b, &(bridge, contact, corr, gain, scale, second)) in p.banks.iter().zip(&baseline)
            {
                assert_eq!((b.bridge, b.contact, b.correction), (bridge, contact, corr));
                if mask == 0 {
                    assert_eq!(
                        (b.radiation, b.scale, b.second, b.lobe),
                        (gain, scale, second, 0.)
                    );
                }
            }
        }
    }

    #[test]
    fn restrike_velocity_and_tail_are_independent_of_block_length() {
        let mut p = instrument();
        let mut q = instrument();
        for s in [&mut p, &mut q] {
            assert!(s.radiation(255));
        }
        let mut a = vec![[0.; 3]; 2881];
        let mut b = a.clone();
        for (i, v) in [38, 115, 115, 4, 127, 76].into_iter().enumerate() {
            for s in [&mut p, &mut q] {
                if i == 2 {
                    assert!(s.set_environment(25., 72., 8., 442).is_ok());
                }
                if i == 3 {
                    s.reset();
                }
                s.control(64, if i == 5 { 0 } else { 127 });
                for k in 21..=108 {
                    s.note_off(k);
                    assert!(s.note_on(k, v));
                }
            }
            p.process(&mut a);
            for chunk in b.chunks_mut(13) {
                q.process(chunk);
            }
            assert_eq!(a, b);
            assert!(a.iter().flatten().all(|x| x.is_finite() && x.abs() < 2.));
            assert!(a.iter().flatten().any(|&x| x != 0.));
        }
        p.control(120, 0);
        p.process(&mut a);
        assert!(a.iter().flatten().all(|&x| x == 0.));
    }

    #[test]
    fn ramp_reaches_exact_endpoint_and_clears_on_panic() {
        for rate in [44100, 48000, 96000, 192000] {
            let mut p = Pickup {
                base: 100.,
                range: 0.95,
                ..Default::default()
            };
            let mut scale = 0.;
            let dt = 1. / f64::from(rate);
            p.strike(32, dt, &mut scale);
            let start = scale;
            p.strike(115, dt, &mut scale);
            assert_eq!(scale, start);
            assert!(p.goal < start);
            for _ in 0..(0.003 / dt).ceil() as usize {
                p.advance(&mut scale);
            }
            assert_eq!(scale, p.goal);
            p.strike(32, dt, &mut scale);
            p.advance(&mut scale);
            p.clear(&mut scale);
            assert_eq!((p.left, p.velocity), (0, 0));
        }
    }
}
