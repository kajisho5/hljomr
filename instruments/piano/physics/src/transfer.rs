//! Offline interventions on the two sides of the bridge (EXP27–29).
use super::{K, Piano};

#[derive(Clone, Copy)]
pub enum Path {
    ReceiverFundamental,
    ReceiverOvertones,
    WithoutSourceSecond,
}

impl Piano {
    /// Remove a reciprocal bridge path before the first frame. The oscillator
    /// still sees the hammer and damper. Remove its static compliance as well.
    pub fn select_path(&mut self, receiver: u8, path: Path) -> Result<(), &'static str> {
        if self.scheduled || self.tick != 0 || !(43..=108).contains(&receiver) {
            return Err("select an octave pair before playback");
        }
        let note = match path {
            Path::WithoutSourceSecond => receiver - 12,
            _ => receiver,
        };
        let key = &mut self.keys[(note - 21) as usize];
        let bank = &mut key.string;
        for i in 0..K {
            let remove = match path {
                Path::ReceiverFundamental => i != 0,
                Path::ReceiverOvertones => i == 0,
                Path::WithoutSourceSecond => i == 1,
            };
            if !remove || bank.bridge[i] == 0. {
                continue;
            }
            let a = bank.w2[i];
            let b = bank.split.get(i).copied().unwrap_or_default();
            // Diagonal of the inverse of [[a,b],[b,a]].
            key.correction -= bank.bridge[i].powi(2) * a / (bank.mass * (a * a - b * b));
            bank.bridge[i] = 0.;
        }
        Ok(())
    }

    /// Free ringing with identical velocity on both halves of the fundamental.
    pub fn seed_fundamental(&mut self, note: u8) -> Result<(), &'static str> {
        if self.scheduled || self.tick != 0 || !(31..=108).contains(&note) {
            return Err("seed a paired key before playback");
        }
        let k = &mut self.keys[(note - 21) as usize];
        k.held = true;
        k.env = 0.;
        k.string.v[0] = 0.1;
        Ok(())
    }

    /// Energy in the two half-mass strings, excluding bridge interaction.
    pub fn pair_energy(&self, note: u8) -> Option<f64> {
        if self.scheduled || !(31..=108).contains(&note) {
            return None;
        }
        let b = &self.keys[(note - 21) as usize].string;
        let [x, y, v, u] = [b.x[0], b.dx[0], b.v[0], b.dv[0]];
        Some(0.5 * b.mass * (v * v + u * u + b.w2[0] * (x * x + y * y) + 2. * b.split[0] * x * y))
    }
}

impl Piano {
    /// EXP31. Add intrinsic loss (/s) on the selected key at preparation time.
    pub fn add_probe_loss(
        &mut self,
        note: u8,
        fundamental: f64,
        upper: f64,
    ) -> Result<(), &'static str> {
        if self.scheduled
            || self.tick != 0
            || !(21..=108).contains(&note)
            || ![fundamental, upper].iter().all(|v| (0.0..=4.).contains(v))
        {
            return Err("expected a fresh keyboard and finite losses in 0..=4");
        }
        let bank = &mut self.keys[(note - 21) as usize].string;
        for (i, d) in bank.damping.iter_mut().enumerate() {
            *d += if i == 0 { fundamental } else { upper };
        }
        bank.loss_key = None;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn path_retains_the_static_compliance_of_only_the_connected_partials() {
        for path in [
            Path::ReceiverFundamental,
            Path::ReceiverOvertones,
            Path::WithoutSourceSecond,
        ] {
            let mut piano = Piano::keyboard(48000).unwrap();
            piano.select_path(84, path).unwrap();
            for note in [72, 84] {
                let key = &piano.keys[note - 21];
                let b = &key.string;
                let mut correction = 0.;
                for (i, &c) in b.bridge.iter().enumerate() {
                    if b.w2[i] == 0. {
                        continue;
                    }
                    let removed = match path {
                        Path::ReceiverFundamental => note == 84 && i != 0,
                        Path::ReceiverOvertones => note == 84 && i == 0,
                        Path::WithoutSourceSecond => note == 72 && i == 1,
                    };
                    assert_eq!(c == 0., removed);
                    let d = b.split.get(i).copied().unwrap_or_default();
                    correction += 0.5 * c * c / b.mass * (1. / (b.w2[i] + d) + 1. / (b.w2[i] - d));
                }
                assert!((correction - key.correction).abs() < correction * 1e-12);
            }
        }
    }

    #[test]
    fn free_pair_has_known_energy_and_stays_isolated() {
        let mut p = Piano::keyboard(48000).unwrap();
        assert!(p.select_path(42, Path::ReceiverOvertones).is_err());
        assert!(p.seed_fundamental(30).is_err());
        assert!(p.add_probe_loss(84, f64::NAN, 0.).is_err());
        p.select_path(84, Path::ReceiverOvertones).unwrap();
        p.seed_fundamental(84).unwrap();
        let start = p.pair_energy(84).unwrap();
        assert!((start - 0.005 * p.keys[84 - 21].string.mass).abs() < start * 1e-12);
        p.process(&mut [[0.; 8]; 480]);
        assert!(p.pair_energy(84).unwrap() < start);
        assert_eq!(p.pair_energy(72), Some(0.));
        assert!(p.select_path(84, Path::ReceiverFundamental).is_err());
        assert!(p.seed_fundamental(84).is_err());
        assert!(p.add_probe_loss(84, 0., 1.).is_err());
    }
}
