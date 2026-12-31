use super::{Body, Driver, Model, Rotor, Voice};

// Reduced single-register model. A pressure-fed limit cycle supplies the
// moving aperture. Nonlinear flow drives lossy resonances of the bore.
// This cannot predict fingering transitions or the onset pressure.
impl Voice {
    pub(super) fn prepare_pipe(&mut self) {
        let Model::Pipe {
            driver,
            formant,
            attack,
            detune,
            ..
        } = self.model
        else {
            unreachable!()
        };
        let r = self.rate * 2.;
        for (o, f) in self
            .drivers
            .iter_mut()
            .zip([self.hz, self.hz * 2f64.powf(detune / 1200.)])
        {
            *o = Rotor::new(r, f, f64::INFINITY);
            o.y = 0.03;
        }
        self.attack = 1. - (-1. / (r * attack)).exp();
        let cylinder = driver == Driver::Cylinder;
        for i in 1..=14 {
            let f = self.hz * i as f64;
            if f > self.rate * 0.42 {
                break;
            }
            let mut g = 0.32 + 1.35 / (1. + ((f - formant) / (formant * 0.46)).powi(2));
            if cylinder && i % 2 == 0 {
                g *= 0.08
            }
            if let Driver::Lip { cup_hz, .. } = driver {
                // Band of enhanced radiation from the mouthpiece cup.
                let ratio = f / f64::from(cup_hz);
                g *= 0.55 + 1.10 / (1. + (2.3 * (ratio - 1. / ratio)).powi(2));
            }
            self.resonances
                .push(Body::new(r, f, 10. + i as f64 * 1.5, g));
        }
        self.resonances.push(Body::new(r, formant, 3., 0.32));
    }
    pub(super) fn pipe(&mut self) -> f64 {
        let Model::Pipe {
            driver,
            brightness,
            breath,
            detune,
            ..
        } = self.model
        else {
            unreachable!()
        };
        let drive = if self.release.is_none() {
            self.touch
        } else {
            0.
        };
        let mut v = 0.;
        for _ in 0..2 {
            self.level += self.attack * (drive - self.level);
            let l = self.level;
            let osc = |o: &mut Rotor| {
                // Negative damping at low amplitude, positive damping above
                // the pressure-dependent equilibrium. Radius stays bounded.
                let g = 1. + self.attack * 5. * (l - o.x * o.x - o.y * o.y);
                o.x *= g;
                o.y *= g;
                o.tick(0.)
            };
            let mut x = osc(&mut self.drivers[0]);
            if detune != 0. {
                x = 0.64 * x + 0.36 * osc(&mut self.drivers[1]);
            }
            let k = brightness * (0.45 + 0.9 * l);
            let z = x * k;
            let a = match driver {
                // A displaced jet produces asymmetric saturation. Fluctuations
                // in its centre also pass through the narrow edge aperture.
                Driver::Jet => (z + 0.65 * (brightness - 0.9) + 1.6 * breath * self.noise).tanh(),
                Driver::Cylinder => z.tanh(),
                Driver::Single => (0.72 + z).max(0.) * (1. - 0.26 * x).max(0.).sqrt(),
                Driver::Double => (0.5 + z).clamp(0., 1.7) * (1. - 0.4 * x),
                Driver::Lip { opening, .. } => {
                    let gap = f64::from(opening) * 0.001;
                    (gap + z).max(0.) * (1. + 0.8 * x + 0.5 * x * x)
                }
                Driver::Free => ((z + 0.36).abs() - 0.22).max(0.) + 0.62 * x,
            };
            let turbulence = breath * self.noise * (1. + 0.4 * x.abs());
            let flow = l * (a + turbulence);
            // AC coupling removes the static flow through the opening.
            self.prev += (flow - self.prev) * (90. / self.rate);
            let u = flow - self.prev;
            let filtered: f64 = self.resonances.iter_mut().map(|m| m.tick(u)).sum();
            v += filtered + 0.065 * u;
            if driver == Driver::Jet {
                // Direct turbulence at the edge bypasses the column.
                v += l * 0.55 * turbulence;
            }
        }
        0.5 * v
    }
}
