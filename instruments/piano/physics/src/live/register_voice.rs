//! EXP1513–1518. Register transitions around the three C5 courses.
//! No new modes or sample-rate work. Rebuild at instrument setup.
use super::{Bank, Key, Live, c5, ease};

const BRIDGE: u8 = 1;
const PICKUP: u8 = 2;
const TAIL: u8 = 4;
pub(super) const ALL: u8 = BRIDGE | PICKUP | TAIL;
// Study-only combinations retain the two rejected handovers for reproduction.
const PILOT: u8 = ALL | 8;
const WIDE: u8 = ALL | 16;

impl Live {
    /// 0 restores the previous voice. Playback uses the complete preset.
    /// The study build also exposes the two isolated paths and the pilot.
    pub fn register_voice(&mut self, mask: u32) -> bool {
        let trial = cfg!(feature = "decay-probe")
            && [BRIDGE, PICKUP, PILOT, WIDE]
                .into_iter()
                .any(|x| u32::from(x) == mask);
        if mask != 0 && mask != u32::from(ALL) && !trial {
            return false;
        }
        if self.register_voice == mask as u8 {
            return true;
        }
        self.register_voice = mask as u8;
        let (t, h, d, a) = self.environment;
        self.set_environment(t, h, d, a).is_ok()
    }
}

pub(super) fn tune(mask: u8, k: &mut Key, unison: bool) {
    let m = f64::from(k.midi);
    if mask & BRIDGE != 0 {
        // The earlier C5 model already applies this transfer at 71..73.
        // Blend at the two outer limits in log gain, not in frequency.
        let mix = match k.midi {
            58..=70 => ease((m - 57.) / 4.),
            74..=79 => 1.,
            80..=81 if mask != ALL => 1. - ease((m - 79.) / 3.),
            _ => 0.,
        };
        if mix > 0. {
            let mut cutoff = 1850. + 350. * ease((m - 73.) / 5.);
            let mut mix = mix;
            if mask == ALL || mask == WIDE {
                if m < 71. {
                    cutoff = 1980. - 130. * ease((m - 64.) / 6.);
                    mix *= 0.62 + 0.38 * ease((m - 65.) / 5.);
                } else {
                    mix *= 1. - 0.2 * ease((m - 74.) / 3.);
                }
            } else {
                cutoff -= 250. * (1. - ease((m - 65.) / 6.));
            }
            for (c, w) in k.string.bridge.iter_mut().zip(k.string.w2) {
                let strength = c5::weight(w, cutoff);
                *c *= if mix == 1. {
                    strength
                } else {
                    strength.powf(mix)
                };
            }
        }
    }
    if mask & TAIL != 0 && unison && (77..=79).contains(&k.midi) {
        if mask != PILOT {
            c5::spread(k, 0.8);
            k.string.damping[0] *= 0.83;
        } else {
            c5::spread(k, 2.);
        }
    }
}

pub(super) fn observe(mask: u8, b: &mut Bank, key: u8) {
    if mask & PICKUP == 0 {
        return;
    }
    let m = f64::from(key);
    // At the wound/plain transition restore octave support while easing
    // the shared third-to-sixth partial readout. Leave the bridge alone.
    let neck = ease((m - 46.) / 2.) * (1. - ease((m - 49.) / 4.));
    let low = ease((m - 46.) / 2.) * (1. - ease((m - 48.) / 3.));
    let mid = ease((m - 50.) / 4.) * (1. - ease((m - 54.) / 3.));
    let upper = ease((m - 57.) / 3.) * (1. - ease((m - 68.) / 3.));
    if mask == ALL || mask == WIDE {
        let wound_end = low * (1. - ease(m - 48.));
        b.second *= (1. + 0.85 * neck) as f32;
        b.lobe *= (1. - 0.44 * wound_end - 0.20 * mid - 0.18 * upper) as f32;
    } else {
        b.second *= (1. + 0.7 * neck) as f32;
        b.lobe *= (1. - 0.60 * low - 0.24 * mid - 0.27 * upper) as f32;
    }
}

#[test]
fn reciprocal_weights_and_course_centre_survive_retuning() {
    let mut p = Live::new(48000, 2., 1.).unwrap();
    assert!(p.prepare_profile(1512));
    let read = |p: &Live| {
        let b = &p.banks[74 - 21];
        let s = &p.piano.keys[78 - 21].string;
        let g = f64::from(p.banks[78 - 21].side.third_spring());
        let product = (s.w2[0].powi(2) - s.split[0].powi(2)).sqrt() * (0.5 * g.sqrt()).asin();
        (b.bridge, b.contact, product)
    };
    for pitch in [440, 442] {
        p.set_environment(22., 60., 4., pitch).unwrap();
        let before = read(&p);
        assert!(p.register_voice(7) && !p.register_voice(8));
        let after = read(&p);
        assert!((before.2 / after.2 - 1.).abs() < 1e-7);
        for j in 0..7 {
            let gain = after.0[j] / before.0[j];
            assert!((gain - after.1[j] / before.1[j]).abs() < 1e-6);
            if j == 0 {
                assert!(gain > 0.999);
            }
            if j == 6 {
                assert!(gain < 0.03);
            }
        }
        p.set_environment(22., 60., 4., pitch).unwrap();
        assert_eq!(after, read(&p));
        assert!(p.register_voice(0));
        assert_eq!(before, read(&p));
    }
}
