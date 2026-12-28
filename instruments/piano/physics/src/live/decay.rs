//! EXP907–1000. Adjust only coefficients at configuration time.
use super::{Bank, Key, Live};

#[cfg(feature = "decay-probe")]
impl Live {
    pub fn decay_probe(&mut self, loss: f64, spread: f64, gain: f64) -> bool {
        if ![loss, spread, gain]
            .into_iter()
            .all(|x| (0.1..=5.).contains(&x))
        {
            return false;
        }
        self.probe = [loss, spread, gain];
        let (t, h, d, a) = self.environment;
        self.set_environment(t, h, d, a).is_ok()
    }
}
#[cfg(feature = "decay-probe")]
pub(super) fn tune(k: &mut Key, factors: [f64; 3]) {
    if (91..=92).contains(&k.midi) {
        k.string.damping[0] *= factors[0];
        k.string.split[0] *= factors[1];
    }
}
#[cfg(feature = "decay-probe")]
pub(super) fn project(b: &mut Bank, key: u8, factors: [f64; 3]) {
    if key >= 77 {
        b.second *= factors[2] as f32;
        b.lobe *= factors[2] as f32;
    }
}

impl Live {
    /// EXP1000. Independently select the two-key unison and upper radiation.
    pub fn decay(&mut self, bits: u32) -> bool {
        if bits > 3 {
            return false;
        }
        if self.decay_mask == bits as u8 {
            return true;
        }
        self.decay_mask = bits as u8;
        let (t, h, d, a) = self.environment;
        self.set_environment(t, h, d, a).is_ok()
    }
}

// A voicing for this particular instrument. No change to the reference pitch.
pub(super) fn unison(k: &mut Key) {
    let (loss, width) = match k.midi {
        91 => (0.52, 1.22),
        92 => (1.25, 0.65),
        _ => return,
    };
    k.string.damping[0] *= loss;
    k.string.split[0] *= width;
}

// Read velocities from the existing second and higher partials. A new
// strike must start from the configured observation, never the last gain.
pub(super) fn readout(b: &mut Bank, key: u8, base: [f32; 2]) {
    if key < 77 {
        return;
    }
    let soft = 1. - super::ease((f64::from(b.pickup.velocity) - 38.) / 77.);
    let gain = match key {
        77..=79 | 82..=84 => 0.72,
        86..=87 | 90 | 94 | 96 => 0.81,
        91 => 2.6,
        92..=93 => 0.75 + 0.58 * soft,
        95 | 97..=98 => 1.12,
        99 => 2.35,
        101..=103 => 1.35 + 1.12 * soft,
        104..=108 => 1. + 1.58 * soft,
        _ => 1.,
    } as f32;
    b.second = base[0] * gain;
    b.lobe = base[1] * gain;
}

// Loss of the free string after the existing velocity-dependent unison.
// Called only after restoring the reference loss, including on climate changes.
pub(super) fn third(b: &mut Bank, key: u8) {
    if key == 91 {
        let pp = 1. - super::ease((f64::from(b.pickup.velocity) - 38.) / 38.);
        b.side.loss[0] *= (1. + 0.48 * pp) as f32;
    } else if key == 92 {
        let strong = super::ease((f64::from(b.pickup.velocity) - 42.) / 58.);
        b.side.loss[0] *= (1. - 0.20 * strong) as f32;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn piano() -> Live {
        let mut p = Live::new(48000, 2., 1.).unwrap();
        assert!(p.prepare_profile(1000) && p.action(0., 0.15, 0.25));
        p
    }

    #[test]
    fn switches_restore_old_profile_and_do_not_accumulate() {
        for (bit, key) in [(1, 91), (1, 92), (2, 78), (2, 108)] {
            let (mut a, mut b) = (piano(), piano());
            assert!(a.prepare_profile(900) && !a.decay(4));
            assert!(b.decay(bit));
            for p in [&mut a, &mut b] {
                p.set_environment(22., 65., 6., 442).unwrap();
                assert!(p.note_on(key, 38));
            }
            let (mut x, mut y) = (vec![[0.; 3]; 6200], vec![[0.; 3]; 6200]);
            a.process(&mut x);
            b.process(&mut y);
            assert_ne!(x, y);
            for p in [&mut a, &mut b] {
                p.control(120, 0);
            }
            assert!(b.decay(0));
            for p in [&mut a, &mut b] {
                assert!(p.note_on(key, 115));
            }
            a.process(&mut x);
            b.process(&mut y);
            assert_eq!(x, y);
        }
    }
    #[test]
    fn repeat_velocity_and_climate() {
        for k in [91, 92, 103] {
            let mut p = piano();
            let i = usize::from(k - 21_u8);
            let read = |b: &Bank| (b.second, b.lobe, b.side.loss[0]);
            assert!(p.note_on(k, 38));
            let first = read(&p.banks[i]);
            for v in [115, 76, 38, 38] {
                assert!(p.note_on(k, v));
            }
            assert_eq!(first, read(&p.banks[i]));
            p.set_environment(20., 50., 0., 440).unwrap();
            assert_eq!(first, read(&p.banks[i]));
        }
    }
}
