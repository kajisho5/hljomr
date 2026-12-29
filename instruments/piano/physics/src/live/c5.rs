//! EXP1507–1512. Audition the same mechanical change on three adjacent courses.
use super::{Bank, Key, Live, phase};

#[derive(Clone, Copy, PartialEq)]
pub(super) struct Trial {
    width: f64,
    angle: f32,
    second: f32,
    upper: f32,
    dynamic: bool,
    filter: Filter,
}

#[derive(Clone, Copy, PartialEq)]
enum Filter {
    Flat,
    #[cfg(feature = "decay-probe")]
    Variable,
    #[cfg(feature = "decay-probe")]
    Fixed,
    Bridge,
}

// Sixth-order magnitude only. Apply to modal coefficients at setup or
// when the contact shape changes. No time-domain filter or extra delay.
pub(super) fn weight(w2: f64, cutoff: f64) -> f64 {
    let x = w2 / (std::f64::consts::TAU * cutoff).powi(2);
    1. / (1. + x.powi(6)).sqrt()
}

pub(super) fn spread(key: &mut Key, width: f64) {
    let ratio = |k: &Key| (k.string.split[0] / k.string.w2[0]).atanh();
    let old = ratio(key);
    phase::tune(key, [width, 1., 1., 1.]);
    // Satellites::tune puts string 3 at -1.5 * 0.105 * atanh(split/w2)
    // relative to the pair. Restore the log mean of all three strings.
    let centre = (0.105 * (ratio(key) - old)).exp();
    key.string.w2[0] *= centre;
    key.string.split[0] *= centre;
}

impl Trial {
    pub const OFF: Self = Self {
        width: 1.,
        angle: 0.,
        second: 1.,
        upper: 1.,
        dynamic: false,
        filter: Filter::Flat,
    };
    pub fn tune(self, key: &mut Key) {
        if self.width == 1. {
            return;
        }
        if self.filter == Filter::Bridge {
            for (c, w) in key.string.bridge.iter_mut().zip(key.string.w2) {
                *c *= weight(w, 1850.);
            }
        }
        spread(key, self.width);
    }
    #[cfg(feature = "decay-probe")]
    pub fn shape(self, strike: &mut [f64], w2: &[f64], velocity: f64) {
        let cutoff = match self.filter {
            Filter::Variable => 1550. + 800. * velocity,
            #[cfg(feature = "decay-probe")]
            Filter::Fixed => 1850.,
            _ => return,
        };
        for (a, &w) in strike.iter_mut().zip(w2) {
            *a *= weight(w, cutoff);
        }
    }
    pub fn observe(self, b: &mut Bank) {
        b.side.rotate_hit(self.angle);
        b.second *= self.second;
        b.lobe *= self.upper;
    }
    pub fn strike(self, b: &mut Bank, base: f32) {
        if self.dynamic {
            let v = f64::from(b.pickup.velocity);
            b.lobe = base * (1. + 3. * super::ease((v - 38.) / 77.) as f32);
        }
    }
}

impl Live {
    pub fn c5_voice(&mut self, on: u32) -> bool {
        let filter = match on {
            0 | 1 => Filter::Flat,
            2 => Filter::Bridge,
            #[cfg(feature = "decay-probe")]
            3 => Filter::Fixed,
            #[cfg(feature = "decay-probe")]
            4 => Filter::Variable,
            _ => return false,
        };
        let trial = match on {
            0 => Trial::OFF,
            _ => Trial {
                width: 3.2,
                angle: -0.35,
                second: 0.5,
                upper: 1.,
                dynamic: true,
                filter,
            },
        };
        self.set_c5(trial)
    }
    fn set_c5(&mut self, trial: Trial) -> bool {
        if self.c5 == trial {
            return true;
        }
        self.c5 = trial;
        let (t, h, d, a) = self.environment;
        self.set_environment(t, h, d, a).is_ok()
    }
    #[cfg(feature = "decay-probe")]
    pub fn c5_probe(&mut self, width: f64, angle: f32, read: f32) -> bool {
        if !(0.5..=4.).contains(&width)
            || !(-1.0..=1.).contains(&angle)
            || !(0.0..=8.).contains(&read)
        {
            return false;
        }
        self.set_c5(Trial {
            width,
            angle,
            second: read.min(1.),
            upper: read.max(1.),
            dynamic: false,
            filter: Filter::Flat,
        })
    }
}

#[cfg(test)]
#[test]
fn course_centre_and_repeated_strikes_are_stable() {
    let mut p = Live::new(48000, 2., 1.).unwrap();
    // Product of all three uncoupled frequencies, using the actual
    // third-string recurrence as well as the two nominal frequencies.
    let product = |p: &Live, i: usize| {
        let pair = &p.piano.keys[i].string;
        let g = f64::from(p.banks[i].side.third_spring());
        (pair.w2[0].powi(2) - pair.split[0].powi(2)).sqrt() * 2. * (0.5 * g.sqrt()).asin()
    };
    for key in 71..=73 {
        let i = usize::from(key - 21);
        assert!(p.prepare_profile(1500));
        p.set_environment(25., 60., 2., 442).unwrap();
        let before = product(&p, i);
        assert!(p.c5_voice(1) && !p.c5_voice(5));
        assert!((product(&p, i) / before - 1.).abs() < 1e-7);
        assert!(p.note_on(key, 115));
        let gain = p.banks[i].lobe;
        assert!(p.note_on(key, 38));
        assert_eq!(gain, 4. * p.banks[i].lobe);
        if key == 72 {
            assert_ne!(gain, 0.);
        }
        assert!(p.note_on(key, 115));
        assert_eq!(gain, p.banks[i].lobe);
        p.set_environment(25., 60., 2., 442).unwrap();
        assert_eq!(gain, p.banks[i].lobe);
        p.control(120, 0);
    }
}

#[cfg(test)]
#[test]
fn rolloff_preserves_fundamental_tuning() {
    let mut p = Live::new(48000, 2., 1.).unwrap();
    assert!(p.prepare_profile(1509));
    let spring = p.banks[51].spring;
    let base = p.banks[51].bridge;
    let input = p.banks[51].contact;
    assert!(p.prepare_profile(1512));
    assert_eq!(spring, p.banks[51].spring);
    let b = &p.banks[51];
    for i in 0..7 {
        let ratio = b.bridge[i] / base[i];
        assert!((ratio - b.contact[i] / input[i]).abs() < 1e-6);
        if i == 0 {
            assert!(ratio > 0.999);
        }
        if i == 6 {
            assert!(ratio < 0.03);
        }
    }
    assert!(p.prepare_profile(1509));
    assert_eq!(base, p.banks[51].bridge);
}
