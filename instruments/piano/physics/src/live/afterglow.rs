//! EXP401–450. Dispersive second partial, unison and low-force contact.
//! Coefficients are register-wide hypotheses, not recorded waveforms.
use super::{Bank, Key, Live, ease};

impl Live {
    pub fn afterglow(&mut self, bits: u32) -> bool {
        let Ok(mask) = u8::try_from(bits) else {
            return false;
        };
        if self.afterglow == mask {
            return true;
        }
        self.afterglow = mask;
        self.rim.clear();
        let (t, h, d, a) = self.environment;
        self.set_environment(t, h, d, a).is_ok()
    }
}

fn zone(k: f64, a: f64, b: f64, c: f64, d: f64) -> f64 {
    ease((k - a) / (b - a)) * (1. - ease((k - c) / (d - c)))
}

pub(super) fn tune(mask: u8, k: &mut Key) {
    let m = f64::from(k.midi);
    let s = &mut k.string;
    if mask & 16 != 0 {
        // Change beating at the tenor/treble transition without moving A4.
        s.split[0] *= 1. + 0.52 * zone(m, 78., 83., 86., 91.);
    }
    if mask & 32 != 0 {
        s.damping[0] *=
            1. - 0.22 * zone(m, 78., 83., 86., 91.) + 0.06 * zone(m, 95., 99., 101., 104.);
    }
}

pub(super) fn project(mask: u8, b: &mut Bank, key: u8) {
    let m = f64::from(key);
    if mask & 2 != 0 {
        b.second *= 1.
            - (0.78 * zone(m, 96., 99., 100., 103.)
                - 0.48 * zone(m, 89., 92., 96., 99.)
                - 0.95 * zone(m, 100., 102., 103., 106.)) as f32;
    }
    b.pickup.quiet = if mask & 4 != 0 {
        (0.84 * zone(m, 65., 72., 78., 84.) + 0.67 * zone(m, 85., 90., 91., 98.)) as f32
    } else {
        0.
    };
    if mask & 128 != 0 {
        b.bloom.prompt += (0.32 * zone(m, 54., 59., 60., 65.) - 0.30 * zone(m, 69., 78., 94., 99.)
            + 0.94 * zone(m, 96., 100., 103., 108.)) as f32;
    }
}

// Soft strikes excite less short-wavelength motion. This weighting acts on
// the contact coordinates in both directions, once per change of hammer shape.
pub(super) fn felt(key: u8, v: f64, j: usize) -> f64 {
    let soft = 1. - ease((v - 0.25) / 0.48);
    let m = f64::from(key);
    let high = zone(m, 48., 53., 55., 59.) + zone(m, 61., 66., 67., 71.);
    let order = (j as f64 - 1.).clamp(0., 4.);
    1. / (1. + soft * high * 0.90 * order * order)
}

pub(super) fn unison(b: &mut Bank, key: u8, v: u8, dt: f64) {
    let m = f64::from(key);
    let soft = 1. - ease((f64::from(v) - 32.) / 71.);
    let amount = 0.41 * zone(m, 48., 54., 60., 66.)
        + 0.43 * zone(m, 65., 71., 74., 79.)
        + 0.53 * zone(m, 80., 88., 97., 102.);
    b.side.loss[0] = (2. * dt * b.base_loss[0] * 0.93 * (1. - amount * soft)) as f32;
}

// The impulsive load also excites the large modes of the rim and case.
// Shared, one-way radiation. No additional force returns to the strings.
pub(super) struct Rim([super::Knock; 4]);
impl Rim {
    pub fn new(dt: f64) -> Self {
        Self(
            [(109., 0.37), (190., 0.49), (258., 0.24), (312., 0.21)]
                .map(|(f, t)| super::Knock::new(dt, f, t)),
        )
    }
    pub fn clear(&mut self) {
        for r in &mut self.0 {
            r.clear();
        }
    }
    pub fn read(&mut self, load: f32) -> f32 {
        let mut y = 0.;
        for (r, gain) in self.0.iter_mut().zip([0.012, -0.022, 0.016, 0.011]) {
            r.v += load * (0.47 * gain);
            y += r.sample();
        }
        y
    }
}

// Loss of the second partial rises with strike intensity. Rebuild from
// the original loss on every change, including wear, retuning and reset.
pub(super) fn second(k: &mut Key, b: &mut Bank, wear: f32, dt: f64) {
    let m = f64::from(k.midi);
    if m <= 92. {
        return;
    }
    let v = ease((f64::from(b.pickup.velocity) - 34.) / 66.);
    let extra =
        (3.15 * zone(m, 92., 98., 101., 109.) + 0.40 * ease((m - 94.) / 10.)) * (0.14 + 0.86 * v);
    let d = (b.base_loss[1] + extra) * (1. + f64::from(wear) * (0.25 + 1.5 / 13.));
    k.string.damping[1] = d;
    k.string.loss_key = None;
    b.hit.loss = None;
    b.drag[1] = (2. * d * dt) as f32;
    b.drag[super::K + 1] = b.drag[1];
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
        assert!(p.voicing(63) && p.afterglow(bits) && !p.afterglow(256));
        p
    }

    #[test]
    fn controls_are_independent_and_reversible() {
        for (mask, key, v) in [
            (1, 100, 115),
            (2, 100, 115),
            (4, 78, 38),
            (8, 54, 38),
            (16, 84, 115),
            (32, 108, 115),
            (64, 96, 38),
            (128, 60, 115),
        ] {
            let mut p = piano(mask);
            let mut q = piano(0);
            let render = |t: &mut Live| {
                assert!(t.note_on(key, v));
                let mut y = vec![[0.; 3]; 4800];
                t.process(&mut y);
                assert!(y.iter().flatten().all(|a| a.is_finite()));
                y
            };
            assert_ne!(render(&mut p), render(&mut q), "mask {mask}");
            p.control(120, 0);
            q.control(120, 0);
            assert!(p.afterglow(0));
            assert_eq!(render(&mut p), render(&mut q));
        }
    }

    #[test]
    fn soft_and_loud_restrikes_do_not_compound_loss() {
        let mut p = piano(255);
        let mut q = piano(255);
        for v in [38, 115, 38, 38, 115] {
            for t in [&mut p, &mut q] {
                t.control(64, 127);
                for key in 21..=108 {
                    assert!(t.note_on(key, v));
                }
            }
            let mut a = vec![[0.; 3]; 2649];
            let mut b = a.clone();
            p.process(&mut a[..89]);
            for x in a[89..].chunks_mut(128) {
                p.process(x);
            }
            for x in b.chunks_mut(23) {
                q.process(x);
            }
            assert!(a.iter().flatten().all(|x| x.is_finite()));
            assert_eq!(a, b);
        }
        p.control(120, 0);
        let mut z = [[1.; 3]; 256];
        p.process(&mut z);
        assert_eq!(z, [[0.; 3]; 256]);
        let mut fresh = piano(255);
        for t in [&mut p, &mut fresh] {
            t.set_environment(22., 60., 4., 442).unwrap();
            assert!(t.action(0., 0.32, 0.25));
            for k in [54, 84, 96, 100, 108] {
                assert!(t.note_on(k, 38));
            }
        }
        let mut a = vec![[0.; 3]; 4800];
        let mut b = a.clone();
        p.process(&mut a);
        fresh.process(&mut b);
        assert!(a == b);
    }
}
