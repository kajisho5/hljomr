//! EXP33–44. Live variant. The reference time stepper remains independent.
use super::{J, K, Key, Piano, Voicing, climate::Climate};
use std::f64::consts::PI;

const N: usize = K + 2;
type Row = [f32; N];

#[derive(Default)]
struct Bank {
    x: Row,
    delta: Row,
    spring: Row,
    drag: Row,
    pad: Row,
    drive: Row,
    contact: Row,
    bridge: Row,
    hammer: Row,
    projection: [f32; J],
    correction: f32,
    radiation: f32,
    scale: f32,
    effective: f32,
}

#[inline(always)]
fn dot(a: &Row, b: &Row) -> f32 {
    let mut sums = [0.; 4];
    for i in 0..N {
        sums[i % 4] += a[i] * b[i];
    }
    (sums[0] + sums[1]) + (sums[2] + sums[3])
}

impl Bank {
    fn configure(&mut self, key: &Key, dt: f64) {
        let b = &key.string;
        self.projection = key.contact.map(|x| x as f32);
        self.radiation = (key.radiation_gain / dt) as f32;
        self.scale = (key.bridge_scale / dt) as f32;
        self.correction = 0.;
        // Each half has half the modal mass and receives half the common force.
        // Its acceleration is unchanged. Observation and reaction take the mean.
        for j in 0..N {
            let i = j % K;
            let w2 = b.w2[i]
                + if j >= K {
                    -b.split[i]
                } else {
                    b.split.get(i).copied().unwrap_or(0.)
                };
            if w2 == 0. {
                // A change of tuning can move a partial out of the passband.
                self.x[j] = 0.;
                self.delta[j] = 0.;
                self.bridge[j] = 0.;
                self.hammer[j] = 0.;
                self.drive[j] = 0.;
                self.contact[j] = 0.;
                continue;
            }
            let share = if i < 2 && key.midi >= 31 {
                0.5
            } else if j >= K {
                0.
            } else {
                1.
            };
            let g = 4. * (dt * w2.sqrt() * 0.5).sin().powi(2);
            let compliance = 1. / (b.mass * w2);
            self.spring[j] = g as f32;
            self.drag[j] = (2. * b.damping[i] * dt) as f32;
            self.pad[j] = (2. * b.pad[i] * dt) as f32;
            self.drive[j] = (b.strike[i] * g * compliance) as f32;
            self.contact[j] = (b.bridge[i] * g * compliance) as f32;
            self.bridge[j] = (share * b.bridge[i]) as f32;
            self.hammer[j] = (share * b.strike[i]) as f32;
            self.correction += (share * b.bridge[i].powi(2) * compliance) as f32;
        }
        self.effective = dot(&self.hammer, &self.drive);
    }

    #[inline(always)]
    fn advance(&mut self, bridge: f32, hit: f32, loss: f32) {
        // Difference form avoids subtracting nearly equal positions at A0.
        // 2-2cos(w dt) gives the exact undamped free period. Apply viscous
        // loss to the half-step velocity, not to the equilibrium displacement.
        for i in 0..N {
            let d = self.drag[i] + loss * self.pad[i];
            let acc = self.contact[i] * bridge + self.drive[i] * hit - self.spring[i] * self.x[i];
            self.delta[i] += acc - d * (self.delta[i] + 0.5 * acc);
            self.x[i] += self.delta[i];
        }
    }

    fn strike(&self, k: &mut Key, tick: u64, dt: f64, soft: f64, sub: u32) -> f32 {
        let Some(s) = k.stroke else { return 0. };
        if tick < s.tick || s.hit == 0. {
            return 0.;
        }
        if tick - s.tick < u64::from(sub) {
            k.speed = s.hit;
            k.pos = -0.00035;
        }
        if (tick - s.tick) as f64 * dt >= 0.012 * sub as f64 {
            k.stroke = None;
            return 0.;
        }
        let a = 1. - 0.23 * soft;
        let gap = k.pos + 0.5 * dt * k.speed
            - a * f64::from(dot(&self.hammer, &self.x) + 0.5 * dot(&self.hammer, &self.delta));
        let mut force = 0.;
        if gap > 0. {
            // Implicit contact at mid-step. The hammer and string move apart
            // under the SAME force. Bound the root in [0,gap] on hard attacks.
            let c = 0.25 * (dt * dt / k.hammer_mass + a * a * f64::from(self.effective));
            let stiffness = s.stiffness * (1. - 0.43 * soft);
            let mut depth = gap;
            for _ in 0..5 {
                let slope = c * stiffness * depth.powf(1.45);
                depth -= (depth * (1. + slope) - gap) / (1. + 2.45 * slope);
            }
            force = (gap - depth).max(0.) / c;
        }
        let dv = dt * force / k.hammer_mass;
        k.pos += dt * (k.speed - 0.5 * dv);
        k.speed -= dv;
        (force * a) as f32
    }
}

/// Low strings and bridge, upper strings and bridge, soundboard and support.
pub type Radiation = [f32; 3];

pub struct Live {
    piano: Piano,
    banks: Box<[Bank]>,
    spread: f64,
    coupling: f64,
    dt: f64,
}

impl Live {
    pub fn new(rate: u32, spread: f64, coupling: f64) -> Result<Self, &'static str> {
        let piano = Piano::voiced_keyboard(rate, spread, coupling)?;
        let dt = 1. / rate as f64;
        let banks = piano
            .keys
            .iter()
            .map(|k| {
                let mut b = Bank::default();
                b.configure(k, dt);
                b
            })
            .collect::<Vec<_>>()
            .into_boxed_slice();
        Ok(Self {
            piano,
            banks,
            spread,
            coupling,
            dt,
        })
    }

    pub fn set_environment(
        &mut self,
        temp: f64,
        rh: f64,
        hours: f64,
        pitch: u16,
    ) -> Result<(), &'static str> {
        if !matches!(pitch, 440 | 442) {
            return Err("expected 440 or 442 Hz");
        }
        // Presets always start at the same 20 C, 50% RH equilibrium.
        let mut exposure = Climate::default();
        exposure.advance(temp, rh, hours)?;
        let mut climate = exposure.scales();
        climate.tuning = f64::from(pitch) / 440.;
        let p = &mut self.piano;
        let v = Voicing {
            climate,
            cents: self.spread,
            coupling: self.coupling,
            overrides: &[],
        };
        for (k, b) in p.keys.iter_mut().zip(self.banks.iter_mut()) {
            let settings = Key::new(k.midi, (k.midi as f64 - 48.) / 12., &p.p, p.dt, Some(v));
            b.configure(&settings, self.dt);
        }
        for (j, r) in p.panel.iter_mut().enumerate() {
            r.w = 2. * PI * super::PANEL[j] * climate.panel_frequency;
            r.m = (1.25 + 0.08 * j as f64) * climate.panel_mass;
            r.d = r.w * 0.068 * climate.panel_loss;
        }
        Ok(())
    }

    pub fn note_on(&mut self, key: u8, velocity: u8) -> bool {
        velocity <= 127 && self.piano.note_on(key, velocity as f64 / 127.)
    }
    pub fn note_off(&mut self, key: u8) {
        self.piano.note_off(key);
    }
    pub fn control(&mut self, cc: u8, value: u8) {
        let p = &mut self.piano;
        match cc {
            64 => p.damper(value as f64 / 127.),
            66 => p.sostenuto(value >= 64),
            67 => p.soft(value as f64 / 127.),
            120 => self.reset(),
            121 => {
                p.damper(0.);
                p.soft(0.);
                p.sostenuto(false);
            }
            123 => {
                for key in 21..=108 {
                    p.note_off(key);
                }
            }
            _ => (),
        }
    }
    pub fn reset(&mut self) {
        self.piano.reset();
        for b in &mut self.banks {
            b.x.fill(0.);
            b.delta.fill(0.);
        }
    }
    pub fn process(&mut self, frames: &mut [Radiation]) {
        for frame in frames {
            *frame = self.step();
        }
    }

    fn step(&mut self) -> Radiation {
        let dt = self.dt;
        let p = &mut self.piano;
        p.pedal += (p.target - p.pedal).clamp(-dt / p.p[15], dt / p.p[8]);
        let rest = 1. - ((p.pedal - Piano::DAMPER_START) / 0.75).clamp(0., 1.);
        let mut y = [0f32; 3];
        let mut force = [0f32; J];
        let panel = p.panel.map(|r| r.x as f32);
        for (b, k) in self.banks.iter_mut().zip(p.keys.iter_mut()) {
            let target = if k.held || k.captured || k.midi >= 89 {
                0.
            } else {
                rest
            };
            k.env += (target - k.env).clamp(-dt / 0.007, dt / 0.018);
            let loss = (50. * k.env * k.env) as f32;
            let mut xb = 0.;
            for j in 0..J {
                xb += b.projection[j] * panel[j];
            }
            let hammer = b.strike(k, p.tick, dt, p.soft, p.sub);
            let reaction = dot(&b.bridge, &b.x) - b.correction * xb;
            for j in 0..J {
                force[j] += b.projection[j] * reaction;
            }
            b.advance(xb, hammer, loss);
            let v = if k.midi >= 31 {
                0.5 * (b.delta[0] + b.delta[K] - 0.35 * (b.delta[1] + b.delta[K + 1]))
            } else {
                b.delta[0] - 0.35 * b.delta[1]
            };
            y[usize::from(k.midi >= 64)] +=
                b.radiation * v + 0.00032 * b.scale * dot(&b.bridge, &b.delta);
        }
        p.tick += u64::from(p.sub);
        let frame: f64 = p.panel.iter().map(|r| r.x * r.c * 0.17).sum();
        let mount = p.kb * (frame - p.floor.x);
        p.floor.step(mount, dt, 0.);
        for (j, r) in p.panel.iter_mut().enumerate() {
            r.step(force[j] as f64 - mount * 0.17 * r.c, dt, 0.);
            y[2] += (0.128 * r.v * p.readout[j]) as f32;
        }
        y
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_compass_and_panic() {
        let mut p = Live::new(48000, 2., 1.).unwrap();
        let mut frames = vec![[0.; 3]; 3000];
        for key in 21..=108 {
            assert!(p.note_on(key, 87));
            p.process(&mut frames);
            assert!(frames[..576].iter().flatten().all(|&x| x == 0.));
            assert!(frames.iter().flatten().all(|x| x.is_finite()));
            assert!(
                frames
                    .iter()
                    .any(|x| x[usize::from(key >= 64)].abs() > 1e-6),
                "{key}"
            );
            p.control(120, 0);
            p.process(&mut frames[..128]);
            assert_eq!(frames[..128], [[0.; 3]; 128]);
        }
    }

    #[test]
    fn coupling_is_reciprocal() {
        for coupling in [0., 1.] {
            let mut p = Live::new(48000, 2., coupling).unwrap();
            p.note_on(72, 0);
            p.note_on(60, 100);
            let mut frames = vec![[0.; 3]; 12000];
            p.process(&mut frames);
            let b = &p.banks[72 - 21];
            let motion = dot(&b.delta, &b.delta);
            eprintln!("coupling {coupling} C5 delta squared {motion:e}");
            assert_eq!(motion > 0., coupling > 0.);
            assert_eq!(frames.iter().any(|x| x[2] != 0.), coupling > 0.);
        }
    }

    #[test]
    fn controls_and_restrike() {
        let mut p = Live::new(48000, 2., 1.).unwrap();
        let mut frames = vec![[0.; 3]; 6000];
        p.note_on(60, 90);
        p.control(66, 127);
        p.control(67, 110);
        p.note_on(64, 100);
        p.process(&mut frames);
        p.control(123, 0);
        p.control(64, 80);
        p.process(&mut frames);
        assert_eq!(p.piano.keys[39].env, 0.);
        assert!((0.1..0.9).contains(&p.piano.keys[43].env));
        assert!(p.piano.soft > 0.);
        p.control(121, 0);
        p.process(&mut frames);
        assert_eq!(p.piano.keys[39].env, 1.);
        assert_eq!(p.piano.soft, 0.);
        p.note_on(60, 110);
        p.note_on(60, 120);
        p.process(&mut frames);
        assert!(frames.iter().any(|f| f[0].abs() > 0.001));
    }

    #[test]
    fn split_render_retune_and_extremes() {
        for rate in [44100, 48000, 96000] {
            let mut p = Live::new(rate, 2., 1.).unwrap();
            assert!(p.set_environment(20., 50., 0., 441).is_err());
            assert!(p.set_environment(20., f64::NAN, 1., 442).is_err());
            for k in 21..=108 {
                p.note_on(k, 127);
            }
            let mut a = vec![[0.; 3]; 12000];
            p.process(&mut a[..4097]);
            let x = p.banks[48].x[0];
            let spring = p.banks[48].spring[0];
            p.set_environment(35., 80., 96., 442).unwrap();
            assert_eq!(p.banks[48].x[0], x);
            assert_ne!(spring, p.banks[48].spring[0]);
            p.process(&mut a[4097..]);
            assert!(a.iter().flatten().all(|x| x.is_finite() && x.abs() < 1.));
            p.reset();
            p.set_environment(20., 50., 0., 440).unwrap();
            assert_eq!(spring, p.banks[48].spring[0]);
            for k in 21..=108 {
                p.note_on(k, 127);
            }
            let mut b = vec![[0.; 3]; 4097];
            for block in b.chunks_mut(127) {
                p.process(block);
            }
            assert_eq!(a[..4097], b);
        }
    }
}
