//! EXP1513–1524. Register transitions around C5 and C6.
//! No new modes or sample-rate work. Rebuild at instrument setup.
use super::{Bank, Key, Live, c5, ease};

const BRIDGE: u8 = 1;
const PICKUP: u8 = 2;
const TAIL: u8 = 4;
pub(super) const ALL: u8 = BRIDGE | PICKUP | TAIL;
// Study-only combinations retain the two rejected handovers for reproduction.
const PILOT: u8 = ALL | 8;
const WIDE: u8 = ALL | 16;

// EXP1519–1524. Only complete presets are selectable in playback builds.
const CROSSOVER: u8 = 32;
const RING: u8 = 64;
const BODY: u8 = 128;
pub(super) const HIGH: u8 = ALL | CROSSOVER | RING | BODY;

// Profile selector, normalized to HIGH before decoding individual paths.
pub(super) const EVEN: u8 = 232;
pub(super) const EXACT: u8 = 233;
pub(super) const REFINED: u8 = 234;
pub(super) const EVEN_READOUT: u8 = 235;
pub(super) const COLOUR: u8 = 236;
const JOINT: u8 = HIGH | 8;
pub(super) const STRONG: u8 = HIGH | 16;
pub(super) const LIGHT: u8 = HIGH & !ALL;

fn refined(mask: u8) -> bool {
    matches!(mask, HIGH | STRONG | LIGHT)
}

fn base(mask: u8) -> u8 {
    if mask & (CROSSOVER | RING | BODY) != 0 {
        ALL
    } else {
        mask
    }
}

impl Live {
    /// 0 restores the previous voice. Playback uses the complete preset.
    /// The study build also exposes isolated paths and earlier trials.
    pub fn register_voice(&mut self, mask: u32) -> bool {
        let colour = mask == u32::from(COLOUR);
        let even_readout = colour || mask == u32::from(EVEN_READOUT);
        let refined = even_readout || mask == u32::from(REFINED);
        let exact = refined || mask == u32::from(EXACT);
        let mask = if exact { u32::from(EVEN) } else { mask };
        let trial = cfg!(feature = "decay-probe")
            && [
                BRIDGE,
                PICKUP,
                PILOT,
                WIDE,
                ALL | CROSSOVER,
                ALL | RING,
                ALL | BODY,
                JOINT,
                STRONG,
                LIGHT,
            ]
            .into_iter()
            .any(|x| u32::from(x) == mask);
        if mask != 0
            && mask != u32::from(ALL)
            && mask != u32::from(HIGH)
            && mask != u32::from(EVEN)
            && !trial
        {
            return false;
        }
        if self.register_voice == mask as u8
            && self.exact_pitch == exact
            && self.refined == refined
            && self.even_readout == even_readout
            && self.colour == colour
        {
            return true;
        }
        self.exact_pitch = exact;
        self.refined = refined;
        self.even_readout = even_readout;
        self.colour = colour;
        self.register_voice = mask as u8;
        let (t, h, d, a) = self.environment;
        self.set_environment(t, h, d, a).is_ok()
    }
}

pub(super) fn tune(mask: u8, k: &mut Key, unison: bool) {
    let m = f64::from(k.midi);
    let even = mask == EVEN;
    let study = if even { HIGH } else { mask };
    let mask = base(mask);
    if mask & BRIDGE != 0 {
        // The earlier C5 model already applies this transfer at 71..73.
        // Blend at the two outer limits in log gain, not in frequency.
        let mix = match k.midi {
            58..=70 => ease((m - 57.) / 4.),
            77..=84 if study & CROSSOVER != 0 => 1. - ease((m - 77.) / 8.),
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
                    if study & CROSSOVER != 0 {
                        if study == HIGH {
                            // Keep a rise at G#5. The uniform ramp flattened G#5 and A5.
                            mix *= 1. - 0.39 * ease(m - 79.) * (1. - ease((m - 80.) / 2.));
                        }
                        cutoff += 820. * ease((m - 78.) / 4.);
                    }
                }
            } else {
                cutoff -= 250. * (1. - ease((m - 65.) / 6.));
            }
            if even {
                mix *= super::continuity::bridge(k.midi);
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
    if study & RING != 0 && unison {
        let low = ease((m - 77.) / 2.) * (1. - ease((m - 79.) / 3.));
        let high = ease((m - 82.) / 3.) * (1. - ease((m - 85.) / 5.));
        if refined(study) {
            // The C#6 notch moved earlier when the spacing narrowed.
            // Retain the old spacing there, including D6's phase study.
            let blend = if study != STRONG {
                low * (1. - ease(m - 79.))
            } else {
                low
            };
            if blend > 0. {
                c5::spread(k, 1. - 0.16 * blend);
            }
            let centre = ease((m - 83.) / 2.) * (1. - ease((m - 85.) / 2.));
            k.string.damping[0] *= 1. - 0.10 * low - 0.22 * centre;
            if study != STRONG {
                k.string.damping[0] *= 1. - 0.16 * ease(m - 79.) * (1. - ease((m - 80.) / 2.));
            }
        } else if low + high > 0. {
            c5::spread(k, 1. - 0.21 * low - 0.16 * high);
            k.string.damping[0] *= 1. - 0.12 * low - 0.13 * high;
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
    let mask = if mask == EVEN { HIGH } else { mask };
    if base(mask) & PICKUP == 0 {
        return;
    }
    let m = f64::from(key);
    if mask & BODY != 0 && (78..=91).contains(&key) {
        // Ease the 16 ms component into the sustained direct response.
        let top = (ease((m - 82.) / 2.) * (1. - ease((m - 87.) / 5.))) as f32;
        let relief = if refined(mask) {
            // Keep the onset at C#6, where the recording has a pronounced attack.
            match key {
                85 => 0.,
                86 => 0.7,
                87.. => 0.48,
                _ => 1.,
            }
        } else {
            1.
        };
        let transition = if refined(mask) {
            (ease((m - 76.) / 2.) * (1. - ease((m - 79.) / 2.))) as f32
        } else {
            0.
        };
        b.bloom.prompt -= 0.39 * top * relief + 0.25 * transition;
        b.bloom.rest += 0.10 * top * relief + 0.045 * transition;
        b.bloom.clear();
        let shoulder = (ease((m - 78.) / 2.) * (1. - ease((m - 80.) / 2.))) as f32;
        if refined(mask) {
            b.second *= 1. - 0.12 * shoulder;
            if mask == HIGH {
                let octave = ease((m - 83.) / 2.) * (1. - ease((m - 85.) / 2.));
                b.second *= 1. + 2. * octave as f32;
            }
        } else {
            b.second *= 1. + 0.42 * top - 0.19 * shoulder;
        }
    }
    let mask = base(mask);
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

// Weight the existing hammer projection before the velocity shape is cached.
// Rebuilding the table restores the original anti-alias weights first.
#[cfg(feature = "decay-probe")]
pub(super) fn contact(mask: u8, key: u8, band: &mut [f64; super::K]) {
    let m = f64::from(key);
    let centre = ease((m - 82.) / 3.) * (1. - ease((m - 85.) / 2.));
    // A heavier second-mode contact does not necessarily increase
    // the radiated partial. Its phase relative to the bridge matters.
    band[1] *= if mask == STRONG {
        1. + 0.38 * centre
    } else {
        1. - 0.41 * centre
    };
    band[2] *= 1. + 0.23 * centre * centre;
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

// EXP1531. Retarget the complete series once after all geometry, climate
// and voicing corrections. Preserve dispersion and upper partial beating.
pub(super) fn align(key: &mut Key, a4: u16) {
    let hz = f64::from(a4) * 2f64.powf((f64::from(key.midi) - 69.) / 12.);
    let s = &mut key.string;
    let target = (2. * super::PI * hz).powi(2);
    let centre = (s.w2[0].powi(2) - s.split[0].powi(2)).sqrt();
    let scale = target / centre;
    for w in &mut s.w2[1..] {
        *w *= scale;
    }
    s.split[1] *= scale;
    s.w2[0] = target;
    s.split[0] = 0.;
}

// Reduce frequency pulling by the shared bridge at the fundamental only.
// Keep its radiation and retain the reciprocal higher-mode coupling.
// Rescale the static reaction for the reduced return path.
pub(super) fn stabilize(b: &mut Bank, extra: f32) {
    let feedback = 0.01 + extra;
    for i in [0, super::K] {
        b.correction -= (1. - feedback) * b.bridge[i] * b.contact[i] / b.spring[i];
        b.contact[i] *= feedback;
    }
    if b.side.return_gain != 0. {
        b.correction -= (1. - feedback) * b.side.return_gain * b.side.load[0] / b.side.g[0];
        b.side.load[0] *= feedback;
    }
    // The orthogonal and EXP57 auxiliary oscillators also radiate near f0.
    b.side.g[1] = b.spring[0];
    b.course.g[2] = b.spring[0];
}
