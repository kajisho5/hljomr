//! EXP1201–1300. Modal pair spacing and damping, rebuilt at setup.
use super::{Key, Live};
pub(super) fn scale(enabled: bool, key: u8) -> Option<[f64; 4]> {
    if !enabled {
        return None;
    }
    match key {
        86 => Some([2.15, 1.1, 1.35, 1.0]),
        _ => None,
    }
}
pub(super) fn tune(k: &mut Key, v: [f64; 4]) {
    let s = &mut k.string;
    for j in 0..2 {
        // Preserve the geometric centre of the two normal frequencies.
        if s.w2[j] == 0. {
            continue;
        }
        let old = s.split[j] / s.w2[j];
        let new = old * v[j * 2];
        s.w2[j] *= ((1. - old * old) / (1. - new * new)).sqrt();
        s.split[j] = new * s.w2[j];
        s.damping[j] *= v[j * 2 + 1];
    }
}
impl Live {
    pub fn phase(&mut self, on: u32) -> bool {
        if on > 1 {
            return false;
        }
        if self.phase == (on == 1) {
            return true;
        }
        self.phase = on == 1;
        let (t, h, d, a) = self.environment;
        self.set_environment(t, h, d, a).is_ok()
    }
    #[cfg(feature = "decay-probe")]
    pub fn phase_probe(&mut self, values: [f64; 4]) -> bool {
        self.phase_probe_at(86, values)
    }

    #[cfg(feature = "decay-probe")]
    pub fn phase_probe_at(&mut self, key: u8, values: [f64; 4]) -> bool {
        if !(21..=108).contains(&key) || !values.iter().all(|v| (0.05..=6.).contains(v)) {
            return false;
        }
        self.phase_trial = Some((key, values));
        let (t, h, d, a) = self.environment;
        self.set_environment(t, h, d, a).is_ok()
    }
}

#[cfg(test)]
#[test]
fn phase_profile_returns_to_frame() {
    let mut p = Live::new(48000, 2., 1.).unwrap();
    let mut render = |id| {
        assert!(p.prepare_profile(id));
        assert!(p.note_on(86, 115));
        let mut x = vec![[0.; 3]; 8192];
        p.process(&mut x);
        p.control(120, 0);
        x
    };
    let old = render(1200);
    let new = render(1300);
    assert_ne!(old, new);
    assert_eq!(old, render(1200));
}

#[cfg(test)]
#[test]
fn spacing_preserves_pair_centres_and_is_local() {
    let mut p = Live::new(48000, 2., 1.).unwrap();
    let read = |p: &Live, i: usize| {
        let s = &p.piano.keys[i - 21].string;
        (s.w2, s.split, s.damping)
    };
    assert!(p.prepare_profile(1200));
    let before = read(&p, 86);
    let adjacent = read(&p, 87);
    assert!(p.phase(1) && !p.phase(2));
    assert_eq!(adjacent, read(&p, 87));
    let after = read(&p, 86);
    for j in 0..2 {
        let old = before.0[j].powi(2) - before.1[j].powi(2);
        let new = after.0[j].powi(2) - after.1[j].powi(2);
        assert!((new / old - 1.).abs() < 1e-12);
        assert!(after.1[j].abs() > before.1[j].abs());
    }
    assert!(p.phase(0));
    assert_eq!(before, read(&p, 86));
}

#[test]
fn material_profile_changes_d6_and_restores_phase() {
    let mut p = Live::new(48000, 2., 1.).unwrap();
    let mut render = |id| {
        assert!(p.prepare_profile(id));
        assert!(p.note_on(86, 38));
        let mut x = vec![[0.; 3]; 8192];
        p.process(&mut x);
        p.control(120, 0);
        x
    };
    let a = render(1300);
    let b = render(1400);
    assert_ne!(a, b);
    assert_eq!(a, render(1300));
}

#[cfg(all(test, feature = "decay-probe"))]
#[test]
fn probe_spacing_changes_only_requested_key_and_preserves_pitch_centre() {
    let mut p = Live::new(48000, 2., 1.).unwrap();
    assert!(p.prepare_profile(1500));
    let read = |p: &Live, note: u8| {
        let s = &p.piano.keys[usize::from(note - 21)].string;
        (s.w2[0], s.split[0])
    };
    let original = [71, 72, 73, 86].map(|k| read(&p, k));
    let half = [0.5, 1., 1., 1.];
    assert!(!p.phase_probe_at(20, half));
    assert!(!p.phase_probe_at(109, half));
    assert!(!p.phase_probe_at(72, [f64::NAN, 1., 1., 1.]));
    assert!(p.phase_probe_at(72, half));
    let after = [71, 72, 73, 86].map(|k| read(&p, k));
    for i in [0, 2, 3] {
        assert_eq!(after[i], original[i]);
    }
    let (a, b) = original[1];
    let (c, d) = after[1];
    assert!(b.abs() > 0.);
    assert!((2. * d / c / (b / a) - 1.).abs() < 1e-12);
    assert!(((c * c - d * d) / (a * a - b * b) - 1.).abs() < 1e-12);
    assert!(p.phase_probe(half));
    assert_eq!(read(&p, 72), original[1]);
    assert_ne!(read(&p, 86), original[3]);
}
