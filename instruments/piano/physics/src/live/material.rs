//! EXP1301–1400. One-factor comparisons on freshly configured instruments.
use super::Live;
#[cfg(feature = "decay-probe")]
use super::{Key, Scale};
#[cfg(feature = "decay-probe")]
#[derive(Default, Clone, Copy)]
pub(super) struct Trial(pub u8, pub u8, pub f64);
#[cfg(feature = "decay-probe")]
impl Trial {
    pub fn adjust(self, g: &mut Scale, k: &mut Key) {
        let Self(note, kind, x) = self;
        if k.midi != note || x == 1. {
            return;
        }
        let original = *g;
        match kind {
            1 => {
                g.length *= x;
                g.location /= x;
                g.tension *= x * x;
                g.rigidity /= x.powi(4);
            }
            2 => {
                *g = Scale::gauged(k.midi, x, 1.);
            }
            3 => g.rigidity *= x,
            4 => {
                g.tension *= x;
                g.rigidity /= x;
            }
            5 => k.hammer_mass *= x,
            7 => g.location *= x,
            8 => g.width *= x,
            9 => {
                for a in &mut k.string.bridge {
                    *a *= x;
                }
            }
            _ => {}
        }
        // The wound register already interpolates modal mass in Scale::apply.
        if k.midi >= 49 {
            k.string.mass *= g.tension / original.tension * original.length / g.length;
        }
    }
}
#[cfg(feature = "decay-probe")]
impl Live {
    pub fn material_probe(&mut self, key: u8, kind: u8, x: f64) -> bool {
        if !(21..=108).contains(&key) || !(1..=12).contains(&kind) || !(0.5..=1.5).contains(&x) {
            return false;
        }
        self.trial_material = Trial(key, kind, x);
        let (t, r, h, p) = self.environment;
        if self.set_environment(t, r, h, p).is_err() {
            return false;
        }
        match kind {
            6 => self.felt *= x,
            10 | 11 => {
                for mode in &mut self.piano.panel {
                    // Homogeneous bending proxy: frequency scales with h sqrt(E/rho).
                    let ratio = if kind == 10 { x } else { x.sqrt() };
                    mode.w *= ratio;
                    mode.d *= ratio;
                    if kind == 10 {
                        mode.m *= x;
                    }
                }
            }
            12 => self.banks[usize::from(key - 21)].side.return_gain *= x as f32,
            _ => {}
        }
        true
    }
}

impl Live {
    pub fn material(&mut self, on: u32) -> bool {
        if on > 1 {
            return false;
        }
        if self.material == (on == 1) {
            return true;
        }
        self.material = on == 1;
        let (t, h, d, a) = self.environment;
        self.set_environment(t, h, d, a).is_ok()
    }
}

// Measured changes to the second partial's pickup, not a material property.
// Use the existing continuous velocity weights; don't compound on restrikes.
pub(super) fn pickup(key: u8, pp: f64, ff: f64) -> f32 {
    let (p, m, f) = match key {
        77 | 79 | 81 | 89 | 94 | 97 | 99 | 102 => (1., 1., 1.65),
        80 => (1., 1.65, 1.65),
        91 => (1.65, 1., 1.),
        93 => (1.65, 1., 0.63),
        104 | 106 => (1., 1., 0.63),
        _ => return 1.,
    };
    (m + (p - m) * pp + (f - m) * ff) as f32
}

#[cfg(test)]
#[test]
fn setup_does_not_accumulate_on_restrike_or_retuning() {
    let mut p = Live::new(48000, 2., 1.).unwrap();
    assert!(p.prepare_profile(1300));
    let strike = |p: &mut Live| {
        assert!(p.note_on(93, 38));
        let b = &p.banks[93 - 21];
        (
            b.side.loss[0],
            b.drag[0],
            b.second,
            p.strikes[86 - 21].geometry.location,
        )
    };
    let orig = strike(&mut p);
    assert!(p.prepare_profile(1400) && !p.material(2));
    let first = strike(&mut p);
    assert_ne!(orig, first);
    for v in [38, 76, 115, 38] {
        assert!(p.note_on(93, v));
        assert_eq!(first, strike(&mut p));
    }
    p.set_environment(20., 50., 0., 440).unwrap();
    assert_eq!(first, strike(&mut p));
    assert!(p.prepare_profile(1300));
    assert_eq!(orig, strike(&mut p));
}
