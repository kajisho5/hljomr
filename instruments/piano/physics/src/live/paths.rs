//! EXP802–900. Change the existing losses and readouts at setup and strike.
use super::{Bank, Key, Live, ease};
fn band(m: f64, a: f64, b: f64, c: f64, d: f64) -> f64 {
    ease((m - a) / (b - a)) * (1. - ease((m - c) / (d - c)))
}
impl Live {
    /// Set up a named study profile. Rebuild all coefficients once, after
    /// the individual switches have cleared their own transient state.
    pub fn prepare_profile(&mut self, model: u32) -> bool {
        if !matches!(
            model,
            801 | 900
                | 1000
                | 1100
                | 1200
                | 1300
                | 1400
                | 1410
                | 1500
                | 1509
                | 1512
                | 1518
                | 1524
                | 1527
                | 1531
                | 1750
                | 1759
                | 1761
        ) {
            return false;
        }
        self.batching = true;
        let valid = self.registers(7)
            && self.study(511)
            && self.horizon(super::horizon::ALL, 36, true)
            && self.resonance(1048575)
            && self.treble(15)
            && self.grand(1048575)
            && self.concert(2097151)
            && self.radiation(255)
            && self.voicing(63)
            && self.afterglow(255)
            && self.projection(255)
            && self.reduction(63)
            && self.balance(1)
            && self.paths(if model >= 900 { 63 } else { 0 })
            && self.decay(if model >= 1000 { 3 } else { 0 })
            && self.soft_tone(u32::from(model >= 1100))
            && self.frame(if model >= 1200 { 7 } else { 0 })
            && self.phase(u32::from(model >= 1300))
            && self.material(u32::from(model >= 1400))
            && self.winding_trim(u32::from(model == 1410))
            && self.scale_voice(u32::from(model >= 1500))
            && self.c5_voice(match model {
                1509 => 1,
                1512 | 1518 | 1524 | 1527 | 1531 | 1750 | 1759 | 1761 => 2,
                _ => 0,
            })
            && self.register_voice(if model == 1761 {
                u32::from(super::register_voice::COLOUR)
            } else if model == 1759 {
                u32::from(super::register_voice::EVEN_READOUT)
            } else if model == 1750 {
                u32::from(super::register_voice::REFINED)
            } else if model == 1531 {
                u32::from(super::register_voice::EXACT)
            } else if model == 1527 {
                u32::from(super::register_voice::EVEN)
            } else if model == 1524 {
                u32::from(super::register_voice::HIGH)
            } else if model == 1518 {
                u32::from(super::register_voice::ALL)
            } else {
                0
            });
        self.batching = false;
        let (t, h, d, a) = self.environment;
        self.set_environment(t, h, d, a).is_ok() && valid
    }

    pub fn paths(&mut self, bits: u32) -> bool {
        if bits > 63 {
            return false;
        }
        if self.paths_mask == bits as u8 {
            return true;
        }
        self.paths_mask = bits as u8;
        let (t, h, d, a) = self.environment;
        self.set_environment(t, h, d, a).is_ok()
    }
}
pub(super) fn tune(mask: u8, k: &mut Key) {
    let m = f64::from(k.midi);
    let s = &mut k.string;
    if mask & 1 != 0 {
        let deep = 1. - ease((m - 28.) / 12.);
        for d in &mut s.damping[1..] {
            *d *= 1. - 0.17 * deep;
        }
    }
    if mask & 2 != 0 {
        // Middle-register bridge radiation persists too long around C4.
        s.damping[0] *= 1. + 0.14 * band(m, 57., 62., 67., 71.);
        s.split[0] *= 1. - 0.18 * band(m, 67., 72., 74., 78.);
    }
    if mask & 4 != 0 {
        // Avoid compounding earlier spread increases in the upper unisons.
        let shoulder = band(m, 74., 80., 88., 96.);
        s.split[0] *= 1. - (-0.14 + 0.525 * ease((m - 81.) / 6.)) * shoulder;
    }
    if mask & 8 != 0 {
        let high = band(m, 76., 81., 90., 97.);
        s.damping[0] *= 1. - 0.13 * high;
    }
    if mask & 16 != 0 {
        let tip = ease((m - 95.) / 9.);
        s.damping[0] *= 1. - 0.12 * tip;
    }
}
pub(super) fn project(mask: u8, b: &mut Bank, m: f64, dt: f64) {
    if mask & 1 != 0 {
        b.bloom.prompt -= 0.14 * (1. - ease((m - 28.) / 11.)) as f32;
    }
    if mask & 2 != 0 {
        let middle = band(m, 40., 48., 68., 77.) as f32;
        b.bloom.prompt -= 0.19 * middle;
        b.bloom.body += 0.17 * band(m, 40., 48., 56., 64.) as f32;
        b.lobe *= 1. + 0.42 * band(m, 46., 49., 52., 55.) as f32;
        b.second *= 1. - 0.36 * band(m, 61., 64., 65., 67.) as f32;
    }
    if mask & 8 != 0 {
        let t = band(m, 75., 80., 91., 96.);
        b.bloom.rest *= 1. - 0.12 * t as f32;
        b.bloom.body += 0.34 * t as f32;
        if t > 0. {
            b.bloom.slow = (-dt / (0.119 - 0.045 * t)).exp() as f32;
        }
    }
    if mask & 16 != 0 {
        // Both the cabinet and the differential pickup observe 190 Hz.
        let tip = ease((m - 96.) / 9.) as f32;
        b.rim_gain *= 1. - 0.11 * tip;
        b.case_gain *= 1. - 0.085 * tip;
    }
    b.bloom.clear();
}

// Scale the low-force term from afterglow for soft notes in this profile.
// Only the free third string gets the longer decay.
pub(super) fn soft(mask: u8, b: &mut Bank, key: u8) {
    let m = f64::from(key);
    let v = b.pickup.velocity;
    if v == 0 || mask == 0 {
        return;
    }
    let soft = 1. - ease((f64::from(v) - 36.) / 68.);
    let amount = if mask & 8 != 0 {
        0.21 * band(m, 75., 80., 92., 98.)
    } else {
        0.
    } + if mask & 2 != 0 {
        0.11 * band(m, 57., 63., 72., 77.)
    } else {
        0.
    } + if mask & 16 != 0 {
        0.22 * ease((m - 94.) / 7.)
    } else {
        0.
    };
    if amount > 0. {
        b.side.loss[0] *= (1. - amount * soft) as f32;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::live::horizon;
    fn build() -> Live {
        let mut p = Live::new(48000, 2., 1.).unwrap();
        assert!(p.registers(7) && p.study(511) && p.horizon(horizon::ALL, 36, true));
        assert!(p.resonance(1048575) && p.treble(15) && p.grand(1048575));
        assert!(p.concert(2097151) && p.action(0., 0.15, 0.25));
        assert!(p.radiation(255) && p.voicing(63) && p.afterglow(255) && p.projection(255));
        assert!(p.reduction(63) && p.balance(1));
        p
    }
    fn strike(p: &mut Live, key: u8, v: u8) -> Vec<[f32; 3]> {
        let mut out = vec![[0.; 3]; 6200];
        assert!(p.note_on(key, v));
        p.process(&mut out);
        assert!(out.iter().flatten().all(|x| x.is_finite()));
        out
    }
    #[test]
    fn switches_survive_environment_change_and_restore_801() {
        for (i, key) in [28, 55, 84, 89, 106, 81].into_iter().enumerate() {
            let (mut a, mut b) = (build(), build());
            assert!(b.paths(1 << i) && !b.paths(64));
            for p in [&mut a, &mut b] {
                p.set_environment(22., 60., 4., 442).unwrap();
            }
            assert_ne!(strike(&mut a, key, 76), strike(&mut b, key, 76), "path {i}");
            for p in [&mut a, &mut b] {
                p.control(120, 0);
            }
            assert!(b.paths(0));
            assert_eq!(
                strike(&mut a, key, 115),
                strike(&mut b, key, 115),
                "restore {i}"
            );
        }
    }
    #[test]
    fn third_string_loss_is_not_compounded() {
        let mut p = build();
        assert!(p.paths(63));
        for k in [60, 77, 82, 91, 103] {
            let i = usize::from(k - 21);
            assert!(p.note_on(k, 38));
            let first = p.banks[i].side.loss[0];
            for v in [115, 38, 38] {
                assert!(p.note_on(k, v));
            }
            assert_eq!(p.banks[i].side.loss[0], first);
            p.set_environment(20., 50., 0., 440).unwrap();
            assert_eq!(p.banks[i].side.loss[0], first);
        }
    }
}

#[cfg(feature = "path-probe")]
impl Live {
    /// Isolate the contact-only readout and observe unstruck strings.
    pub fn winding_probe(&mut self, held: u8, factor: f32) -> f64 {
        assert!((21..=36).contains(&held));
        let i = usize::from(held - 21);
        self.packed = false;
        self.banks[i].wound_gain *= factor;
        self.banks[i].winding *= factor;
        self.banks
            .iter()
            .enumerate()
            .filter(|(j, _)| *j != i)
            .map(|(_, b)| {
                assert_eq!(b.winding, 0.);
                b.x.iter().map(|&x| f64::from(x).powi(2)).sum::<f64>()
            })
            .sum()
    }
}

#[test]
fn scale_profile_restores_material_and_winding() {
    let mut piano = Live::new(48000, 2., 1.).unwrap();
    let mut take = |model, note, velocity| {
        assert!(piano.prepare_profile(model));
        assert!(piano.note_on(note, velocity));
        let mut samples = vec![[0.; 3]; 8192];
        piano.process(&mut samples);
        piano.control(120, 0);
        samples
    };
    for note in [21, 28, 52, 65, 86, 97, 108] {
        let old = take(1400, note, 115);
        let new = take(1500, note, 115);
        assert_ne!(old, new);
        take(1410, note, 38);
        assert_eq!(new, take(1500, note, 115));
        assert_eq!(old, take(1400, note, 115));
    }
}

#[cfg(test)]
#[test]
fn c5_profile_is_local_reversible_and_audible() {
    let mut piano = Live::new(48000, 2., 1.).unwrap();
    assert!(piano.prepare_profile(1500));
    let read = |p: &Live| {
        p.piano
            .keys
            .iter()
            .map(|k| (k.string.w2, k.string.split))
            .collect::<Vec<_>>()
    };
    let base = read(&piano);
    assert!(piano.prepare_profile(1509));
    for (i, (old, new)) in base.into_iter().zip(read(&piano)).enumerate() {
        assert_eq!(old != new, (71..=73).contains(&(i + 21)));
    }
    let mut take = |model, v| {
        assert!(piano.prepare_profile(model));
        assert!(piano.note_on(72, v));
        let mut x = vec![[0.; 3]; 8192];
        piano.process(&mut x);
        assert!(x.iter().flatten().all(|a| a.is_finite()));
        piano.control(120, 0);
        x
    };
    for v in [38, 76, 115] {
        let old = take(1500, v);
        assert_ne!(old, take(1509, v));
        assert_eq!(old, take(1500, v));
    }
}

#[cfg(test)]
#[test]
fn register_voicing_preserves_the_c5_courses_and_resets() {
    let mut p = Live::new(48000, 2., 1.).unwrap();
    let read = |p: &Live| {
        p.banks
            .iter()
            .map(|b| (b.spring, b.contact, b.bridge, b.second, b.lobe))
            .collect::<Vec<_>>()
    };
    assert!(p.prepare_profile(1512));
    let before = read(&p);
    assert!(p.prepare_profile(1518));
    let after = read(&p);
    for key in [21, 36, 43, 71, 72, 73, 84, 97, 108] {
        assert_eq!(before[key - 21], after[key - 21]);
    }
    for key in [48, 54, 60, 69, 70, 74, 78] {
        assert_ne!(before[key - 21], after[key - 21]);
    }
    assert!(p.prepare_profile(1512));
    assert_eq!(before, read(&p));
}

#[test]
fn high_register_restores_previous_settings() {
    let mut p = Live::new(48000, 2., 1.).unwrap();
    let read = |p: &Live| {
        p.banks
            .iter()
            .map(|b| {
                (
                    b.spring,
                    b.contact,
                    b.bridge,
                    b.second,
                    b.drag,
                    b.bloom.prompt,
                )
            })
            .collect::<Vec<_>>()
    };
    assert!(p.prepare_profile(1518));
    let old = read(&p);
    assert!(p.prepare_profile(1524));
    let new = read(&p);
    for note in [21, 48, 72, 74, 76, 92, 99, 108] {
        assert_eq!(old[note - 21], new[note - 21]);
    }
    for note in [78, 79, 80, 81, 84, 85, 86, 88] {
        assert_ne!(old[note - 21], new[note - 21]);
    }
    for v in [38, 115, 76, 38] {
        assert!(p.note_on(85, v));
    }
    assert!(p.prepare_profile(1518));
    assert_eq!(old, read(&p));
}

#[test]
fn continuity_restores_g_sharp_after_velocity_changes() {
    let mut p = Live::new(48000, 2., 1.).unwrap();
    let i = 80 - 21;
    let take = |p: &mut Live, v| {
        assert!(p.note_on(80, v));
        (p.banks[i].second, p.banks[i].bridge)
    };
    assert!(p.prepare_profile(1524));
    let old = take(&mut p, 76);
    assert!(p.prepare_profile(1527));
    let current = take(&mut p, 76);
    assert!(current.0.abs() < old.0.abs() * 0.5);
    assert_ne!(current.1, old.1);
    for v in [38, 115, 96, 48, 66, 106, 1, 127] {
        take(&mut p, v);
    }
    assert_eq!(current, take(&mut p, 76));
    assert!(p.prepare_profile(1524));
    assert_eq!(old, take(&mut p, 76));
}

#[test]
fn exact_pitch_all_keys() {
    use super::{K, PI};
    for rate in [44100, 48000, 88200, 96000, 176400, 192000] {
        let mut p = Live::new(rate, 2., 1.).unwrap();
        assert!(p.prepare_profile(1527));
        let snapshot = |p: &Live| {
            p.banks
                .iter()
                .map(|b| (b.spring, b.contact, b.course.g, b.side.g, b.correction))
                .collect::<Vec<_>>()
        };
        let old = snapshot(&p);
        assert!(p.prepare_profile(1531));
        assert_ne!(snapshot(&p), old);
        for (t, h, hours, a) in [(20., 50., 0., 440), (23., 65., 3., 442)] {
            p.set_environment(t, h, hours, a).unwrap();
            for (i, b) in p.banks.iter().enumerate() {
                let k = i + 21;
                let target = f64::from(a) * 2f64.powf((k as f64 - 69.) / 12.);
                assert!(b.correction.is_finite());
                assert_eq!(b.course.detune, 0.);
                for spring in [
                    b.spring[0],
                    b.spring[K],
                    b.side.g[0],
                    b.side.g[1],
                    b.course.g[2],
                ] {
                    let hz = (0.5 * f64::from(spring).sqrt()).asin() / (PI * p.dt);
                    assert!((1200. * (hz / target).log2()).abs() < 0.0001, "{k} {hz}");
                }
            }
        }
        p.set_environment(20., 50., 0., 440).unwrap();
        assert!(p.prepare_profile(1527));
        assert_eq!(old, snapshot(&p));
    }
}

#[test]
fn action_profile_preserves_pitch_and_resets() {
    let mut p = Live::new(48000, 2., 1.).unwrap();
    let snapshot = |p: &Live| {
        p.banks
            .iter()
            .map(|b| {
                (
                    b.spring,
                    b.rail_gain,
                    b.bloom.prompt,
                    b.bloom.rest,
                    b.side.g,
                )
            })
            .collect::<Vec<_>>()
    };
    assert!(p.prepare_profile(1531));
    let old = snapshot(&p);
    assert!(p.prepare_profile(1750));
    let current = snapshot(&p);
    assert!(current[87 - 21].1.abs() < old[87 - 21].1.abs());
    for (a, b) in old.iter().zip(&current) {
        assert_eq!(a.0, b.0);
        assert_eq!(a.4, b.4);
    }
    assert_eq!(&old[..55], &current[..55]);
    assert!(p.prepare_profile(1531));
    assert_eq!(old, snapshot(&p));
    assert!(p.prepare_profile(1750));
    assert_eq!(current, snapshot(&p));
}

#[test]
fn audition_1759_is_reversible_and_does_not_retune() {
    let mut p = Live::new(48000, 2., 1.).unwrap();
    let render = |p: &mut Live, profile| {
        assert!(p.prepare_profile(profile));
        p.silence();
        let freq = p.banks[85 - 21].frequency;
        assert!(p.score_on(85, 80));
        let mut data = vec![[0.; 3]; 8192];
        p.process(&mut data);
        assert!(data.iter().flatten().all(|x| x.is_finite()));
        (freq, data)
    };
    let (freq, before) = render(&mut p, 1750);
    let (other, after) = render(&mut p, 1759);
    assert_eq!(freq, other);
    assert!(after.iter().zip(&before).any(|(a, b)| a != b));
    let (_, back) = render(&mut p, 1750);
    assert!(before == back);
}

#[test]
fn temporal_register_is_reversible() {
    fn render(p: &mut Live, profile: u32, key: u8) -> (f64, Vec<[f32; 3]>) {
        assert!(p.prepare_profile(profile));
        p.control(120, 0);
        assert!(p.score_on(key, 76));
        let mut out = vec![[0.; 3]; 8192];
        p.process(&mut out);
        assert!(out.iter().flatten().all(|s| s.is_finite()));
        (p.banks[usize::from(key - 21)].frequency[0], out)
    }
    let mut p = Live::new(48000, 2., 1.).unwrap();
    let (hz, old) = render(&mut p, 1759, 87);
    let (new_hz, new) = render(&mut p, 1761, 87);
    let direct = |p: &Live, key: usize| {
        let b = &p.banks[key - 21];
        (b.frequency, b.second, b.drag, b.bloom.prompt, b.bloom.body)
    };
    let initial = direct(&p, 87);
    assert_eq!(hz, new_hz);
    assert!(old != new);
    assert!(render(&mut p, 1759, 87).1 == old);
    // An undamped treble string can respond through the shared bridge to C4.
    // Preserve C4's own tuning and radiation. Bound the indirect residual.
    let a = render(&mut p, 1759, 60).1;
    let control = direct(&p, 60);
    let b = render(&mut p, 1761, 60).1;
    assert_eq!(direct(&p, 60), control);
    let residual = a
        .iter()
        .flatten()
        .zip(b.iter().flatten())
        .map(|(x, y)| f64::from(x - y).powi(2))
        .sum::<f64>();
    let energy = a
        .iter()
        .flatten()
        .map(|x| f64::from(*x).powi(2))
        .sum::<f64>();
    let db = 10. * (residual / energy).log10();
    assert!(db < -80., "C4 residual {db:.2} dB relative to 1759");
    p.control(120, 0);
    for velocity in [115, 38, 76, 76] {
        assert!(p.score_on(87, velocity));
        if velocity == 76 {
            assert_eq!(direct(&p, 87), initial);
        }
        p.process(&mut [[0.; 3]; 1800]);
        p.control(120, 0);
    }
    let last = render(&mut p, 1761, 87).1;
    assert_eq!(direct(&p, 87), initial);
    assert!(last == new);
}
