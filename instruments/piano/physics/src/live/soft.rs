//! EXP1001–1100. Adjust the fundamental decay and two upper radiation paths.
use super::{Bank, K, Key, Live};

// Apply once after restoring the existing third-string loss and pickup gains.
fn loss(k: &mut Key, b: &mut Bank, dt: f64, wear: f32, main: f64, side: f32) {
    let d = b.base_loss[0] * (1. + f64::from(wear) * 0.25) * main;
    k.string.damping[0] = d;
    b.drag[0] = (2. * d * dt) as f32;
    b.drag[K] = b.drag[0];
    k.string.loss_key = None;
    b.hit.loss = None;
    b.side.loss[0] *= side;
}

#[cfg(feature = "decay-probe")]
impl Live {
    // A single application to an isolated strike, never exposed in playback builds.
    pub fn soft_probe(&mut self, key: u8, mode: u32, a: f64, b: f64) -> bool {
        if !(77..=108).contains(&key) || ![a, b].into_iter().all(|x| (0.1..=3.).contains(&x)) {
            return false;
        }
        let i = usize::from(key - 21);
        let bank = &mut self.banks[i];
        self.packed = false;
        match mode {
            1 => loss(
                &mut self.piano.keys[i],
                bank,
                self.dt,
                self.wear,
                a,
                b as f32,
            ),
            2 => {
                bank.second *= a as f32;
                bank.lobe *= b as f32;
            }
            3 => {
                let k = &mut self.piano.keys[i];
                k.string.strike[1] *= a;
                for v in &mut k.string.strike[2..] {
                    *v *= b;
                }
                bank.hit.project(k);
            }
            4 => {
                let k = &mut self.piano.keys[i];
                for i in 2..K {
                    k.string.damping[i] *= b;
                    bank.drag[i] *= b as f32;
                }
                bank.second *= a as f32;
                k.string.loss_key = None;
                bank.hit.loss = None;
            }
            _ => return false,
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn soft_profile_preserves_old_strikes_and_restores_losses() {
        let mut p = Live::new(48000, 2., 1.).unwrap();
        assert!(p.prepare_profile(1000));
        assert!(p.note_on(91, 38));
        let i = 91 - 21;
        let old = p.banks[i].side.loss[0];
        assert!(p.prepare_profile(1100));
        assert!(p.note_on(91, 38));
        let state = |p: &Live| {
            let b = &p.banks[i];
            (b.drag[0], b.side.loss[0], b.second, b.lobe)
        };
        let first = state(&p);
        assert!(first.1 > old);
        for v in [38, 115, 76, 38] {
            assert!(p.note_on(91, v));
        }
        assert_eq!(state(&p), first);
        assert!(p.set_environment(20., 50., 0., 440).is_ok());
        let fresh = state(&p);
        assert!(p.note_on(91, 100) && p.note_on(91, 38));
        assert_eq!(state(&p), fresh);
        assert!(p.prepare_profile(1000));
        assert_eq!(p.banks[i].side.loss[0], old);
    }
}

impl Live {
    /// EXP1100. Recreate the coefficients from their unmodified baselines.
    pub fn soft_tone(&mut self, value: u32) -> bool {
        if value > 1 {
            return false;
        }
        if self.soft_tone == (value == 1) {
            return true;
        }
        self.soft_tone = value == 1;
        let (t, h, d, a) = self.environment;
        self.set_environment(t, h, d, a).is_ok()
    }
}

// Velocity anchors at 38, 76 and 115. The two transitions have zero
// slope at their endpoints. Leave unaudited high notes alone at pp.
pub(super) fn voice(k: &mut Key, b: &mut Bank, dt: f64, wear: f32, mask: u8, material: bool) {
    let key = k.midi;
    if key < 77 || mask != 3 {
        return;
    }
    let v = f64::from(b.pickup.velocity);
    let pp = 1. - super::ease((v - 38.) / 38.);
    let ff = super::ease((v - 76.) / 39.);
    let mix = |a: f64, m: f64, z: f64| m + (a - m) * pp + (z - m) * ff;

    // Loss of the leading pair and the uncoupled tail, relative to 1000.
    // Recompute from base_loss even on return to a loud strike.
    let (pair, third) = match key {
        85 if material => (0.62, 0.55 * 0.46),
        93 if material => (0.72, 0.65),
        79 => (0.72, 1.5),
        83 | 85 | 86 => (0.72, 0.55),
        88 => (1.25, 1.5),
        90 | 94 => (1., 1.35),
        91 => (1., 1.5),
        92 => (1., 0.8),
        97 | 98 => (1.15, 1.2),
        _ => (1., 1.),
    };
    loss(
        k,
        b,
        dt,
        wear,
        1. + (pair - 1.) * pp,
        (1. + (third - 1.) * pp) as f32,
    );

    // The lobe path is absent here. Damp the existing higher modes,
    // including the ones that reach the microphone through the bridge.
    let high = match key {
        77 => mix(1., 2., 1.45),
        78 | 79 => mix(1.9, 2.8, 2.8),
        80 => mix(1., 1.45, 1.),
        82..=84 => mix(if key == 83 { 1. } else { 1.4 }, 2.8, 2.5),
        86..=88 => mix(1.8, 2., if key == 87 { 1. } else { 2.6 }),
        90 => mix(1., 2.2, 1.5),
        _ => 1.,
    };
    if key <= 90 {
        // A single loss for all upper modes erased the sustained third
        // too soon. Ease its loss back as the shorter overtones recede.
        let third_loss = match key {
            77 | 80 | 82 | 84 | 86..=90 => 1. - 0.25 * (high - 1.).clamp(0., 1.),
            _ => high,
        };
        for j in 2..K {
            let d = b.base_loss[j]
                * (1. + f64::from(wear) * (0.25 + 1.5 * j as f64 / 13.))
                * if j == 2 { third_loss } else { high };
            k.string.damping[j] = d;
            b.drag[j] = (2. * d * dt) as f32;
        }
    }
    // Second partial readout, after decay::readout restores the baseline.
    if material {
        b.second *= super::material::pickup(key, pp, ff);
    }
    b.second *= match key {
        77 => mix(1.4, 1., 1.45),
        78 => mix(0.72, 0.48, 0.48),
        79 => mix(1., 1.25, 1.65),
        80 => mix(0.55, 1.45, 1.9),
        81 => mix(1., 1.3, 1.65),
        82 => mix(0.5, 0.48, 1.45),
        83 | 84 => mix(1.4, 0.48, 0.67),
        85 => mix(1.8, 1.35, 1.2),
        89 => mix(1., 1., 1.75),
        90 => mix(1., 0.6, 1.),
        91 => mix(1.8, 0.88, 1.4),
        92..=94 => mix(
            if key == 93 { 1.65 } else { 1. },
            0.55,
            if key == 94 { 1.4 } else { 0.72 },
        ),
        95 => mix(1.45, 1., 1.25),
        96..=98 => mix(1., 0.65, if key == 96 { 0.75 } else { 1. }),
        99 | 101 | 102 => mix(1., 1.45, 1.4),
        103..=107 => mix(
            1.,
            if key == 106 { 1.35 } else { 0.72 },
            if key == 104 { 0.5 } else { 0.85 },
        ),
        _ => 1.,
    } as f32;
}
