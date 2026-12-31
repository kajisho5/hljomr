use super::{Body, Material, Mode, Model, PI, Rotor, Voice, contact::Pulse};
impl Voice {
    pub(super) fn prepare_pluck(&mut self) {
        let Model::Pluck {
            point,
            loss,
            stiffness,
            pair,
            pickup,
            body,
            ..
        } = self.model
        else {
            unreachable!()
        };
        // A finger releases over a finite interval. A plectrum closer to
        // the bridge is faster. A pickup samples the string after release.
        let duration = (0.00011 + 0.0018 * point) / (0.55 + self.touch);
        self.pulse = Pulse::new(self.rate, duration);
        self.response = 1. - (-2. * PI * 3700. / self.rate).exp();
        // Fourier coefficients of the velocity of a triangular release.
        // A pickup measures at a second position, with a finite aperture.
        for (course, cents) in [0., pair].into_iter().enumerate() {
            if course == 1 && pair == 0. {
                break;
            }
            let root = self.hz * 2f64.powf(cents / 1200.);
            for n in 1..=36 {
                let p = n as f64;
                let f = root * p * ((1. + stiffness * p * p) / (1. + stiffness)).sqrt();
                if f >= self.rate * 0.43 {
                    break;
                }
                let aperture = if pickup > 0. {
                    (PI * p * pickup).sin() / (1. + 0.002 * p * p)
                } else {
                    1.
                };
                let mut weight = (PI * p * point).sin() / p * aperture;
                weight *= (-p * (0.18 - 0.15 * self.touch)).exp() * self.touch;
                if course == 1 {
                    weight *= 0.72;
                }
                let decay = loss / (1. + 0.045 * p + 0.006 * p * p);
                let state = Rotor::new(self.rate, f, decay);
                self.modes.push(Mode {
                    state,
                    weight,
                    damper: (-(12. + 2.4 * p.sqrt() + 6. * (PI * p * 0.18).sin().powi(2))
                        / self.rate)
                        .exp(),
                    start: (course as f64 * 0.002 * self.rate) as u64,
                });
            }
        }
        self.resonances.push(Body::new(self.rate, body, 6., 0.65));
        self.resonances
            .push(Body::new(self.rate, body * 2.24, 4., 0.45));
        self.resonances
            .push(Body::new(self.rate, body * 4.85, 3., 0.36));
    }
    pub(super) fn pluck(&mut self) -> f64 {
        let Model::Pluck { buzz, pickup, .. } = self.model else {
            unreachable!()
        };
        let mut v = 0.;
        let pulse = self.pulse.at(self.time);
        let delay = (0.002 * self.rate) as u64;
        let second = self
            .time
            .checked_sub(delay)
            .map_or(0., |t| self.pulse.at(t));
        for m in &mut self.modes {
            if self.time >= m.start {
                let excitation = (if m.start == 0 { pulse } else { second }) * m.weight;
                let loss = if self.release.is_some() {
                    m.damper * self.damping
                } else {
                    self.damping
                };
                if loss != 1. {
                    m.state.x *= loss;
                    m.state.y *= loss;
                }
                v += m.state.tick(excitation);
            }
        }
        // Unilateral buzzing contact with finite compliance. Resolving
        // the contact before differencing limits high-frequency spikes.
        let old = self.contact;
        self.contact += self.response * ((v - 0.24).max(0.) - self.contact);
        let x = v + buzz * (self.contact - old);
        let body: f64 = self.resonances.iter_mut().map(|m| m.tick(x)).sum();
        if pickup > 0. {
            x + 0.18 * x * x + 0.1 * body
        } else {
            0.58 * x + body
        }
    }
    pub(super) fn prepare_strike(&mut self) {
        let Model::Strike {
            material,
            ratios,
            decay,
            contact_ms,
            sweep,
            ..
        } = self.model
        else {
            unreachable!()
        };
        let width = contact_ms * 0.001 / (0.35 + self.touch);
        self.pulse = Pulse::new(self.rate, width);
        // Share the attack roll-off between the pulse and contact footprint.
        for (i, &r) in ratios.iter().enumerate() {
            let f = self.hz * r;
            if f * (1. + sweep.abs()) > 0.43 * self.rate {
                continue;
            }
            let w = (1. + (0.42 * width * f).powi(2)).recip();
            let weight = self.touch * w / (1. + 0.15 * i as f64);
            let t = decay
                / (1.
                    + r * if material == Material::Plate {
                        0.026
                    } else {
                        0.16
                    });
            let state = Rotor::new(self.rate, f, t);
            self.modes.push(Mode {
                state,
                weight,
                start: 0,
                damper: 1.,
            });
        }
        // A second resonator represents the lower head, coupled bar,
        // or a neighbouring plate mode. Exchange rotates the velocity pair.
        let (ratio, send) = match material {
            Material::Membrane => (1.12, 29.),
            Material::Plate => (1.27, 45.),
            Material::Tine => (1.004, 11.),
            Material::Rotor => (0.996, 7.),
            Material::Metal => (1.011, 9.),
            Material::Wood => (0.971, 12.),
        };
        self.drivers[0] = Rotor::new(self.rate, self.hz * ratio, decay * 0.68);
        (self.exchange_sin, self.exchange_cos) = (send / self.rate).sin_cos();
        // A random force applied every step otherwise builds up with both
        // sample rate and modal lifetime. Scale its RMS by the inverse
        // square root of the number of independent kicks in one decay.
        let density = (48000. / self.rate).sqrt();
        self.scatter_scale = density
            * if material == Material::Plate {
                0.094 / decay.max(1.).sqrt()
            } else {
                0.024
            };
        self.level = self.touch;
        self.glide = sweep * self.touch;
        self.attack = (-1. / (self.rate * 0.042)).exp();
        self.tremolo = Rotor::new(self.rate, 5.2, f64::INFINITY);
        self.tremolo.y = 1.;
        self.resonances
            .push(Body::new(self.rate, self.hz * 0.993, 9., 0.28));
    }
    pub(super) fn strike(&mut self, n: f64) -> f64 {
        let Model::Strike {
            material,
            rattle,
            decay,
            ..
        } = self.model
        else {
            unreachable!()
        };
        let mut sum = 0.;
        let high = n - self.noise;
        let u = self.glide;
        self.glide *= self.attack;
        let pulse = self.pulse.at(self.time);
        let scatter = high * self.level * rattle * self.scatter_scale;
        let partner = &mut self.drivers[0];
        if let Some(m) = self.modes.first_mut() {
            let a = m.state.y;
            let b = partner.y;
            m.state.y = self.exchange_cos * a - self.exchange_sin * b;
            partner.y = self.exchange_sin * a + self.exchange_cos * b;
        }
        partner.x *= self.damping;
        partner.y *= self.damping;
        sum += 0.56 * partner.tick(0.);
        for (i, m) in self.modes.iter_mut().enumerate() {
            let state = &mut m.state;
            let impulse = pulse + if i > 0 { scatter } else { 0. };
            state.x *= self.damping;
            state.y *= self.damping;
            // Transient pitch sweep as a stretched head relaxes.
            // Cayley rotation preserves the norm even for large pitch shifts.
            if u.abs() > 1e-7 {
                let a = 0.5 * state.s * u;
                let k = 2. * a / (1. + a * a);
                let t = state.y - a * state.x;
                state.x += k * t;
                state.y = t - a * state.x;
            }
            sum += state.tick(impulse * m.weight);
        }
        self.level *= self.damping * (1. - 1. / (self.rate * decay * 0.38));
        let shell = self.resonances[0].tick(sum);
        match material {
            Material::Tine => sum + 0.13 * sum * sum + shell,
            Material::Rotor => sum + shell * (1. + 0.92 * self.tremolo.tick(0.)),
            Material::Membrane => {
                sum + shell + rattle * high * self.level * (0.16 + sum.abs().min(1.))
            }
            Material::Plate => sum * 0.55 + 1.8 * high * self.level * rattle,
            _ => sum + shell + scatter,
        }
    }
}
