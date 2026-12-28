//! EXP45–50. Live variant. The reference time stepper remains independent.
use super::{J, K, Key, Piano, Voicing, climate::Climate};
use std::f64::consts::PI;

mod scale;
pub use scale::Scale;
use scale::{ACTION, BASS, BODY, DUPLEX, FIELD, UNISON};
const N: usize = K + 2;
type Row = [f32; N];

#[derive(Default)]
struct Bank {
    x: Row,
    delta: Row,
    spring: Row,
    drag: Row,
    base_loss: [f64; K],
    pad: Row,
    contact: Row,
    bridge: Row,
    previous: f32,
    projection: [f32; J],
    correction: f32,
    radiation: f32,
    scale: f32,
    release: f64,
    sync: bool,
    landing: f32,
    impulse: f32,
    side: scale::Satellites,
    mechanism: bool,
    last_gap: f64,
    last_hit: Option<u64>,
    released: Option<u64>,
    bottom: u32,
    impact: f32,
    shank: [f64; 2],
    contact_time: f64,
    rebound: f64,
    speed_loss: f32,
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
        self.sync = true;
        self.base_loss = key.string.damping;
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

            self.contact[j] = (b.bridge[i] * g * compliance) as f32;
            self.bridge[j] = (share * b.bridge[i]) as f32;

            self.correction += (share * b.bridge[i].powi(2) * compliance) as f32;
        }
        self.previous = dot(&self.bridge, &self.x);
    }

    #[inline(always)]
    fn advance(&mut self, bridge: f32, loss: f32) {
        // Difference form avoids subtracting nearly equal positions at A0.
        // 2-2cos(w dt) gives the exact undamped free period. Apply viscous
        // loss to the half-step velocity, not to the equilibrium displacement.
        for i in 0..N {
            let d = self.drag[i] + loss * self.pad[i];
            let acc = self.contact[i] * bridge - self.spring[i] * self.x[i];
            self.delta[i] += acc - d * (self.delta[i] + 0.5 * acc);
            self.x[i] += self.delta[i];
        }
    }

    // Use the original internal clock only on the struck string while the
    // hammer can be in contact. The driving panel position is held for one frame.
    fn contact_step(
        &mut self,
        k: &mut Key,
        tick: u64,
        sub: u32,
        dt: f64,
        soft: f64,
        bridge: f32,
        loss: f32,
    ) -> bool {
        let Some(s) = k.stroke else { return false };
        if s.hit == 0. || tick + u64::from(sub) <= s.tick {
            return false;
        }
        let h = dt / f64::from(sub);
        let m = &mut k.string;
        if tick <= s.tick {
            self.landing = s.hit as f32;
            self.last_gap = 0.;
            self.contact_time = 0.;
            self.shank = [0.; 2];
            k.speed = s.hit;
        }
        if tick <= s.tick || self.sync {
            self.sync = false;
            for i in 0..K {
                // Convert backward differences to the velocity staggered by h/2.
                let state = |j: usize| {
                    let x = f64::from(self.x[j]);
                    let v = (f64::from(self.delta[j])
                        - 0.5 * f64::from(self.spring[j]) * x * (1. - h / dt))
                        / dt;
                    (x, v)
                };
                let (x, v) = state(i);
                if i < 2 && k.midi >= 31 {
                    let (other, w) = state(K + i);
                    m.x[i] = 0.5 * (x + other);
                    m.v[i] = 0.5 * (v + w);
                    m.dx[i] = 0.5 * (x - other);
                    m.dv[i] = 0.5 * (v - w);
                } else {
                    m.x[i] = x;
                    m.v[i] = v;
                }
            }
        }
        let weight = 1. - 0.23 * soft;
        // The hammer must begin outside the moving string at a restrike.
        // Bound the remaining approach to 1 ms even at velocity one.
        if tick <= s.tick {
            k.pos = weight * m.strike.iter().zip(m.x).map(|(a, x)| a * x).sum::<f64>()
                - (s.hit * 0.001).min(0.00035);
        }
        for t in tick..tick + u64::from(sub) {
            let mut gap = k.pos;
            for i in 0..K {
                gap -= weight * m.strike[i] * m.x[i];
            }
            let force = if t >= s.tick && gap > 0. {
                let mut stiffness = s.stiffness * (1. - 0.43 * soft);
                self.contact_time += h;
                if self.mechanism {
                    let compression = gap / (gap + 0.00035);
                    let hysteresis = if gap < self.last_gap { 0.84 } else { 1. };
                    stiffness *= (0.74 + 0.66 * compression) * hysteresis;
                }
                stiffness * gap.powf(2.45)
            } else {
                0.
            };
            self.last_gap = gap;
            if t >= s.tick {
                if self.mechanism {
                    // Flexural and torsional shank velocities, damped towards
                    // the hammer. Each pole receives a fraction of the impulse.
                    for (v, rate) in self.shank.iter_mut().zip([1450., 3850.]) {
                        *v += h * (0.04 * force / k.hammer_mass - rate * *v);
                        k.speed += h * rate * *v;
                    }
                }
                k.speed -= h * force / k.hammer_mass;
                k.pos += h * k.speed;
            }
            self.impulse += (h * force * weight) as f32;
            m.update(h, loss.into(), force, weight, bridge.into());
        }
        for j in 0..N {
            let i = j % K;
            let x = (m.x[i]
                + if i >= 2 {
                    0.
                } else if j < K {
                    m.dx[i]
                } else {
                    -m.dx[i]
                }) as f32;
            self.delta[j] = x - self.x[j];
            self.x[j] = x;
        }
        if (tick + u64::from(sub) - s.tick) as f64 * h >= 0.012 {
            self.rebound = k.speed;
            k.stroke = None;
        }
        true
    }
}

/// Low strings and bridge, upper strings and bridge, soundboard and support.
pub type Radiation = [f32; 3];

// Three independent, damped mechanical modes. Excitation is an impulse,
// not a recorded click. Coefficients are sample-rate compensated.
struct Knock {
    x: f32,
    v: f32,
    g: f32,
    drag: f32,
}
impl Knock {
    fn new(dt: f64, hz: f64, decay: f64) -> Self {
        Self {
            x: 0.,
            v: 0.,
            g: (4. * (PI * hz * dt).sin().powi(2)) as f32,
            drag: (-2. * dt / decay).exp() as f32,
        }
    }
    fn sample(&mut self) -> f32 {
        self.v = (self.v - self.g * self.x) * self.drag;
        self.x += self.v;
        if self.v.abs() + self.x.abs() < 1e-17 {
            self.clear();
        }
        self.v
    }
    fn clear(&mut self) {
        self.x = 0.;
        self.v = 0.;
    }
}
// EXP51. Extra radiation from partials 15..30 of the wound register.
// Feed-forward only: these modes do not add a second bridge reaction.
#[derive(Default)]
struct Upper {
    pos: Row,
    speed: Row,
    spring: Row,
    loss: Row,
    gain: Row,
    active: bool,
}
fn ease(x: f64) -> f64 {
    let t = x.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
impl Upper {
    fn tune(&mut self, k: &Key, dt: f64, amount: f64, start: usize, rigidity: f64) {
        let f2 = k.string.w2[0];
        for i in 0..N {
            let n = (start + i) as f64;
            let w = (f2 * (1. + rigidity * n * n) / (1. + rigidity)).sqrt() * n;
            self.spring[i] = (4. * (0.5 * w * dt).sin().powi(2)) as f32;
            self.loss[i] = (2. * dt * (0.60 + 0.007 * n * n + 0.00005 * w)) as f32;
            let strike = (PI * n * (0.122 + 0.002 * (f64::from(k.midi) - 48.) / 12.)).sin();
            let sign = if i % 2 == 0 { 1. } else { -1. };
            self.gain[i] = (0.00032 * amount * n * sign * strike * (-0.0018 * n * n).exp()
                / k.string.mass) as f32;
        }
    }
    fn tick(&mut self, impulse: f32, pad: f32, wear: f32, dt: f32) -> f32 {
        if !self.active && impulse == 0. {
            return 0.;
        }
        let mut out = 0.;
        let mut activity = 0.;
        for i in 0..N {
            let drag = self.loss[i] * (1. + 1.75 * wear) + dt * pad;
            let a = self.gain[i] * impulse - self.spring[i] * self.pos[i];
            self.speed[i] += a - drag * (self.speed[i] + 0.5 * a);
            self.pos[i] += self.speed[i];
            out += self.speed[i];
            activity += self.speed[i].abs() + self.pos[i].abs();
        }
        self.active = activity > 1e-10;
        out
    }
    fn clear(&mut self) {
        self.pos.fill(0.);
        self.speed.fill(0.);
        self.active = false;
    }
}

pub struct Live {
    piano: Piano,
    banks: Box<[Bank]>,
    upper: Box<[Upper]>,
    extra: Box<[Upper]>,
    body: scale::Body,
    study: u16,
    mask: u8,
    environment: (f64, f64, f64, u16),
    spread: f64,
    coupling: f64,
    dt: f64,
    felt: f64,
    wear: f32,
    mechanical: f32,
    knocks: [Knock; 3],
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
                b.release = 1.;
                b
            })
            .collect::<Vec<_>>()
            .into_boxed_slice();
        Ok(Self {
            piano,
            banks,
            upper: (21..54)
                .map(|_| Upper::default())
                .collect::<Vec<_>>()
                .into_boxed_slice(),
            extra: (21..54)
                .map(|_| Upper::default())
                .collect::<Vec<_>>()
                .into_boxed_slice(),
            body: scale::Body::new(dt),
            study: 0,
            mask: 0,
            environment: (20., 50., 0., 440),
            spread,
            coupling,
            dt,
            felt: 1.,
            wear: 0.,
            mechanical: 0.,
            knocks: [
                Knock::new(dt, 840., 0.012),
                Knock::new(dt, 360., 0.024),
                Knock::new(dt, 128., 0.05),
            ],
        })
    }

    /// Bit 0 bass, 1 middle, 2 treble. Zero is EXP50.
    pub fn registers(&mut self, mask: u8) -> bool {
        if mask > 7 {
            return false;
        }
        if self.mask == mask {
            return true;
        }
        if (self.mask ^ mask) & 1 != 0 {
            for u in &mut self.upper {
                u.clear();
            }
        }
        self.mask = mask;
        let (t, h, d, a) = self.environment;
        self.set_environment(t, h, d, a).is_ok()
    }
    /// EXP52 groups. The reference mask can also be selected independently.
    pub fn study(&mut self, flags: u16) -> bool {
        if flags > 511 {
            return false;
        }
        if flags == self.study {
            return true;
        }
        self.study = flags;
        for b in &mut self.banks {
            b.side.clear();
            b.bottom = 0;
            b.last_hit = None;
            b.released = None;
            b.speed_loss = 0.;
        }
        for u in &mut self.extra {
            u.clear();
        }
        self.body.clear();
        let (t, h, d, a) = self.environment;
        self.set_environment(t, h, d, a).is_ok()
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
        self.environment = (temp, rh, hours, pitch);
        let mut climate = exposure.scales();
        climate.tuning = f64::from(pitch) / 440.;
        let p = &mut self.piano;
        let v = Voicing {
            climate,
            cents: self.spread,
            coupling: self.coupling,
            overrides: &[],
        };
        let mut bearing = 0.;
        for (k, b) in p.keys.iter_mut().zip(self.banks.iter_mut()) {
            // Crossfade the scale breaks over an octave. Keep mean pitch.
            let midi = f64::from(k.midi);
            let bass = 1. - ease((midi - 42.) / 12.);
            let high = ease((midi - 72.) / 12.);
            let mid = (1. - bass) * (1. - high);
            let overrides = [(
                k.midi,
                [
                    self.spread * (1. - 0.34 * mid),
                    self.spread * (1. - 0.62 * mid),
                ],
            )];
            let voice = if self.mask & 2 != 0 && mid > 0. {
                Voicing {
                    overrides: &overrides,
                    ..v
                }
            } else {
                v
            };
            let mut settings = Key::new(k.midi, (midi - 48.) / 12., &p.p, p.dt, Some(voice));

            if self.mask & 4 != 0 && high > 0. {
                let string = &mut settings.string;
                let stiffness = 0.00018 + 0.0015 * high * ease((midi - 72.) / 36.);
                let location = 0.122 + 0.002 * (midi - 48.) / 12. - 0.048 * high;
                for i in 0..K {
                    let n = (i + 1) as f64;
                    let ratio = (1. + stiffness * n * n) / (1. + stiffness) * 1.00018
                        / (1. + 0.00018 * n * n);
                    string.w2[i] *= ratio;
                    if i < 2 {
                        string.split[i] *= ratio;
                    }
                    if string.w2[i] == 0. || string.w2[i].sqrt() > 2. * PI * 18000. {
                        string.w2[i] = 0.;
                        string.bridge[i] = 0.;
                        string.strike[i] = 0.;
                    } else {
                        string.strike[i] = (PI * n * location).sin() * (-0.00065 * n * n).exp();
                        string.damping[i] -= 0.055 * (midi - 84.).max(0.);
                    }
                }
            }
            let scale = Scale::model(k.midi);
            if self.study != 0 {
                scale.apply(&mut settings, self.study, self.wear, self.mask & 4 != 0);
                bearing += scale.tension * f64::from(scale.strings) * 0.017;
                if self.study & UNISON != 0 && k.midi >= 49 {
                    let s = &mut settings.string;
                    let offset = (0.105 * (s.split[0] / s.w2[0]).atanh()).exp();
                    s.w2[0] *= offset;
                    s.split[0] *= offset;
                }
            }
            if self.mask & 1 != 0 && bass > 0. {
                let i = usize::from(k.midi - 21);
                let rigidity = if self.study & BASS != 0 {
                    scale.rigidity
                } else {
                    0.00018
                };
                self.upper[i].tune(&settings, self.dt, bass, 15, rigidity);
                if self.study & BASS != 0 {
                    self.extra[i].tune(&settings, self.dt, bass * 1.6, 31, rigidity);
                }
            }
            b.configure(&settings, self.dt);
            b.mechanism = self.study & ACTION != 0;
            if self.study != 0 {
                let mut side = std::mem::take(&mut b.side);
                side.tune(&settings, b, self.dt, self.study);
                b.side = side;
            }
            k.hammer_mass = settings.hammer_mass;
            k.string = settings.string;
            Self::age(k, b, self.wear, self.dt);
        }
        if self.study & BODY != 0 {
            self.body.tune(self.dt, rh, hours, bearing / 3000.);
        }
        for (j, r) in p.panel.iter_mut().enumerate() {
            r.w = 2. * PI * super::PANEL[j] * climate.panel_frequency;
            r.m = (1.25 + 0.08 * j as f64) * climate.panel_mass;
            r.d = r.w * 0.068 * climate.panel_loss;
        }
        Ok(())
    }

    // Wear increases losses towards the top of the string spectrum.
    // Restore the baseline each time instead of compounding presets.
    fn age(key: &mut Key, bank: &mut Bank, wear: f32, dt: f64) {
        for i in 0..K {
            let base = bank.base_loss[i];
            let d = base * (1. + f64::from(wear) * (0.25 + 1.5 * i as f64 / 13.));
            key.string.damping[i] = d;
            bank.drag[i] = (2. * d * dt) as f32;
            if i < 2 {
                bank.drag[K + i] = bank.drag[i];
            }
        }
        key.string.loss_key = None;
    }
    /// Felt hardness -1..1, string wear 0..1, mechanism level 0..1.
    pub fn action(&mut self, hardness: f32, wear: f32, level: f32) -> bool {
        if !(-1.0..=1.).contains(&hardness)
            || !(0.0..=1.).contains(&wear)
            || !(0.0..=1.).contains(&level)
        {
            return false;
        }
        self.felt = 2f64.powf(f64::from(hardness) * 0.7);
        self.mechanical = level;
        if self.wear != wear {
            self.wear = wear;
            if self.study & 4 != 0 {
                let (t, h, d, a) = self.environment;
                return self.set_environment(t, h, d, a).is_ok();
            }
            for (k, b) in self.piano.keys.iter_mut().zip(self.banks.iter_mut()) {
                Self::age(k, b, wear, self.dt);
            }
        }
        true
    }
    pub fn note_on(&mut self, key: u8, velocity: u8) -> bool {
        if velocity > 127 || !self.piano.note_on(key, f64::from(velocity) / 127.) {
            return false;
        }
        let i = usize::from(key - 21);
        if let Some(s) = self.piano.keys[i].stroke.as_mut() {
            s.stiffness *= self.felt;
            let b = &mut self.banks[i];
            if velocity != 0 {
                if self.study & BASS != 0 && key < 49 {
                    b.speed_loss = 0.16 * f32::from(velocity) / 127.;
                }
                if b.mechanism {
                    let dt = self.piano.dt;
                    let tick = self.piano.tick;
                    let age = |t: u64| tick.saturating_sub(t) as f64 * dt;
                    if let Some(t) = b.last_hit {
                        s.stiffness *= 1. + 0.16 * (-age(t) / 0.085).exp();
                    }
                    if let Some(t) = b.released {
                        s.hit *= 0.65 + 0.35 * ease(age(t) / 0.024);
                    }
                    b.last_hit = Some(tick);
                    b.released = None;
                }
            }
        }
        self.banks[i].release = 1.;
        true
    }
    pub fn note_off(&mut self, key: u8) {
        self.release(key, 64);
    }
    pub fn release(&mut self, key: u8, speed: u8) {
        if (21..=108).contains(&key) && self.piano.keys[usize::from(key - 21)].held {
            if self.study & ACTION != 0 {
                self.banks[usize::from(key - 21)].released = Some(self.piano.tick);
                self.knocks[0].v -= 0.00013 * (f32::from(speed.min(127)) / 127.).powi(2);
            }
            self.banks[usize::from(key - 21)].release = 0.5 + f64::from(speed.min(127)) / 128.;
        }
        self.piano.note_off(key);
    }
    pub fn cut(&mut self, key: u8) {
        self.piano.cut(key);
    }
    pub fn latency(&self) -> usize {
        self.piano.hammer_latency()
    }
    pub fn pending(&self, key: u8) -> bool {
        self.piano.strike_pending(key)
    }
    pub fn silence(&mut self) {
        self.piano.silence_resonance();
        self.body.clear();
        for u in &mut self.extra {
            u.clear();
        }
        for u in &mut self.upper {
            u.clear();
        }
        for m in &mut self.knocks {
            m.clear();
        }
        for b in &mut self.banks {
            b.side.clear();
            b.bottom = 0;
            b.last_hit = None;
            b.released = None;
            b.speed_loss = 0.;
            b.impact = 0.;
            b.contact_time = 0.;
            b.rebound = 0.;
            b.x.fill(0.);
            b.delta.fill(0.);
            b.previous = 0.;
            b.landing = 0.;
            b.impulse = 0.;
            b.sync = true;
        }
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
                    self.note_off(key);
                }
            }
            _ => (),
        }
    }
    pub fn reset(&mut self) {
        self.piano.reset();
        self.silence();
        for b in &mut self.banks {
            b.release = 1.;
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
        let was = p.pedal;
        p.pedal += (p.target - p.pedal).clamp(-dt / p.p[15], dt / p.p[8]);
        if was != p.pedal && p.pedal == p.target && (p.target == 0. || p.target == 1.) {
            self.knocks[2].v += if p.target == 0. { -0.0015 } else { 0.001 };
        }
        let rest = 1. - ((p.pedal - Piano::DAMPER_START) / 0.75).clamp(0., 1.);
        let mut y = [0f32; 3];
        let mut force = [0f32; J];
        let mut zones = [0.; 2];
        let mut impact = 0.;
        let satellite = self.study & (UNISON | DUPLEX) != 0;
        let panel = p.panel.map(|r| r.x as f32);
        for (b, k) in self.banks.iter_mut().zip(p.keys.iter_mut()) {
            let target = if k.held || k.captured || k.midi >= if b.mechanism { 90 } else { 89 } {
                0.
            } else {
                rest
            };
            if target != k.env {
                let next = k.env
                    + (target - k.env).clamp(
                        -dt / 0.007,
                        dt * b.release
                            / if b.mechanism {
                                0.022 - 0.00008 * f64::from(k.midi - 21)
                            } else {
                                0.018
                            },
                    );
                if k.env < 0.68 && next >= 0.68 {
                    self.knocks[1].v += 0.00019 * b.release as f32;
                }
                k.env = next;
            }
            let loss = (50. * k.env * k.env) as f32
                + b.speed_loss
                + if p.tick < k.cut_until { 50. } else { 0. };
            let mut xb = 0.;
            for j in 0..J {
                xb += b.projection[j] * panel[j];
            }
            let displacement =
                dot(&b.bridge, &b.x) + if satellite { b.side.reaction() } else { 0. };
            let motion = displacement - b.previous;
            b.previous = displacement;
            let reaction = displacement - b.correction * xb;
            for j in 0..J {
                force[j] += b.projection[j] * reaction;
            }

            let v = if k.midi >= 31 {
                0.5 * (b.delta[0] + b.delta[K] - 0.35 * (b.delta[1] + b.delta[K + 1]))
            } else {
                b.delta[0] - 0.35 * b.delta[1]
            };
            let bridge_sound = 0.00032 * b.scale * motion;
            let mut direct = b.radiation * v + bridge_sound;
            let base = (b.delta[0] + b.delta[K]) * 0.5;
            b.impulse = 0.;
            if k.stroke.is_none() || !b.contact_step(k, p.tick, p.sub, dt, p.soft, xb, loss) {
                b.advance(xb, loss);
            } else if b.landing > 0. {
                if b.mechanism {
                    b.bottom = ((0.006 - 0.0008 * b.landing) / dt as f32) as u32;
                    b.impact = b.landing * 0.00026;
                } else {
                    self.knocks[0].v += b.landing * 0.00026;
                }
                b.landing = 0.;
            }
            if b.bottom > 0 {
                b.bottom -= 1;
                if b.bottom == 0 {
                    self.knocks[0].v += b.impact;
                }
            }
            if satellite {
                direct += b.radiation
                    * b.side.advance(
                        xb,
                        b.impulse,
                        2. * dt as f32 * loss * b.pad[0],
                        if b.mechanism { p.soft as f32 } else { 0. },
                        base,
                    );
            }
            if self.study & BODY != 0 {
                zones[usize::from(k.midi >= 49)] += bridge_sound;
                impact += b.impulse * b.radiation * dt as f32 * 0.18 / k.string.mass as f32;
            }
            if self.study & FIELD != 0 {
                let pan = b.side.pan();
                y[0] += direct * (1. - pan);
                y[1] += direct * pan;
            } else {
                y[usize::from(k.midi >= 64)] += direct;
            }
        }
        if self.mask & 1 != 0 {
            for ((u, b), k) in self
                .upper
                .iter_mut()
                .zip(self.banks.iter())
                .zip(p.keys.iter())
            {
                let pad = if p.tick < k.cut_until { 50. } else { 0. };
                y[0] += u.tick(
                    b.impulse,
                    50. * (k.env * k.env) as f32 + pad,
                    self.wear,
                    dt as f32,
                );
            }
        }
        if self.study & BASS != 0 && self.mask & 1 != 0 {
            for ((u, b), k) in self
                .extra
                .iter_mut()
                .zip(self.banks.iter())
                .zip(p.keys.iter())
            {
                let pad = if p.tick < k.cut_until { 50. } else { 0. };
                y[0] += u.tick(
                    b.impulse,
                    50. * (k.env * k.env) as f32 + pad,
                    self.wear,
                    dt as f32,
                );
            }
        }
        if self.study & BODY != 0 {
            y[2] += self.body.sample(zones[0], zones[1], impact);
        }
        p.tick += u64::from(p.sub);
        let frame: f64 = p.panel.iter().map(|r| r.x * r.c * 0.17).sum();
        let mount = p.kb * (frame - p.floor.x);
        p.floor.step(mount, dt, 0.);
        for (j, r) in p.panel.iter_mut().enumerate() {
            r.step(force[j] as f64 - mount * 0.17 * r.c, dt, 0.);
            y[2] += (0.128 * r.v * p.readout[j]) as f32;
        }
        for m in &mut self.knocks {
            y[2] += self.mechanical * m.sample();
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

#[cfg(test)]
mod concert_tests {
    use super::*;
    fn performance(h: f32, w: f32, speed: u8, level: f32) -> Vec<Radiation> {
        let mut p = Live::new(48000, 2., 1.).unwrap();
        assert!(p.action(h, w, level));
        let mut out = vec![[0.; 3]; 24000];
        p.note_on(69, 120);
        p.process(&mut out[..7200]);
        p.release(69, speed);
        p.process(&mut out[7200..12000]);
        p.note_on(69, 87);
        p.process(&mut out[12000..]);
        out
    }
    #[test]
    fn separate_controls_and_release() {
        let a = performance(0., 0., 0, 0.);
        let b = performance(0., 0., 127, 0.);
        assert_eq!(a[..7200], b[..7200]);
        assert_ne!(a[7300..8000], b[7300..8000]);
        for (h, w, n) in [(1., 0., 0.), (-1., 0., 0.), (0., 1., 0.), (0., 0., 1.)] {
            let y = performance(h, w, 0, n);
            assert_ne!(y[..7200], a[..7200]);
            assert!(y.iter().flatten().all(|v| v.abs() < 1.));
        }
    }
    #[test]
    fn mechanism_alone_and_reset() {
        let mut p = Live::new(44100, 2., 1.).unwrap();
        assert!(!p.action(0., f32::NAN, 0.5));
        p.action(0., 0., 1.);
        p.control(64, 127);
        let mut a = vec![[0.; 3]; 3000];
        p.process(&mut a);
        assert!(a.iter().any(|x| x[2] != 0.));
        p.control(120, 0);
        p.process(&mut a);
        assert!(a.iter().flatten().all(|&x| x == 0.));
    }
    #[test]
    fn bright_strike_and_repeated_extremes() {
        let mut p = Live::new(48000, 2., 1.).unwrap();
        let mut a = vec![[0.; 3]; 48000];
        p.note_on(69, 120);
        p.process(&mut a);
        let y: Vec<f32> = a[2400..].iter().map(|s| s.iter().sum()).collect();
        let d = y.windows(2).map(|x| (x[1] - x[0]).powi(2)).sum::<f32>();
        let ratio = (d / y.iter().map(|x| x * x).sum::<f32>()).sqrt();
        assert!((ratio - 0.1397).abs() < 0.01, "{ratio}");
        for pass in 0..20 {
            p.action(1., 1., 1.);
            for k in 21..=108 {
                p.note_on(k, 127);
            }
            p.process(&mut a[..700]);
            p.set_environment(35., 80., 96., if pass % 2 == 0 { 442 } else { 440 })
                .unwrap();
            p.process(&mut a[700..2000]);
            assert!(a[..2000].iter().flatten().all(|x| x.abs() < 2.));
        }
    }
}

#[cfg(test)]
mod register_tests {
    use super::*;

    #[test]
    fn regions_are_independent_and_reversible() {
        let mut piano = Live::new(48000, 2., 1.).unwrap();
        assert!(!piano.registers(8));
        for (key, mask) in [(21, 1), (60, 2), (108, 4)] {
            let mut a = vec![[0.; 3]; 10000];
            let mut b = a.clone();
            piano.note_on(key, 87);
            piano.process(&mut a);
            piano.reset();
            assert!(piano.registers(mask));
            piano.note_on(key, 87);
            piano.process(&mut b);
            assert_ne!(a, b);
            piano.reset();
            assert!(piano.registers(0));
            piano.note_on(key, 87);
            piano.process(&mut b);
            assert!(a == b, "{key} preset failed to restore");
            piano.reset();
        }
    }

    #[test]
    fn scale_changes_while_sounding_and_silences() {
        for rate in [44100, 48000, 96000] {
            let mut piano = Live::new(rate, 2., 1.).unwrap();
            let mut out = vec![[0.; 3]; 4000];
            piano.action(1., 1., 1.);
            for mask in [7, 2, 1, 4, 0, 7] {
                piano.registers(mask);
                for k in 21..=108 {
                    piano.note_on(k, 127);
                }
                piano.process(&mut out[..rate as usize / 70]);
                piano.set_environment(28., 70., 24., 442).unwrap();
                piano.process(&mut out[rate as usize / 70..]);
                assert!(out.iter().flatten().all(|x| x.abs() < 2.));
            }
            piano.control(120, 0);
            piano.process(&mut out);
            assert!(out.iter().flatten().all(|x| *x == 0.));
        }
    }
}

#[cfg(feature = "motion-probe")]
impl Live {
    /// Diagnostic coordinates, without writing audio. Pair mean and
    /// difference speeds, H2, H3, bridge velocity proxy and hammer data.
    pub fn observe(&self, key: u8) -> [f64; 8] {
        let i = usize::from(key - 21);
        let b = &self.banks[i];
        let speed = |i| f64::from(b.delta[i]) / self.dt;
        let pair = |i| {
            if key >= 31 {
                (speed(i) + speed(K + i)) * 0.5
            } else {
                speed(i)
            }
        };
        [
            pair(0),
            speed(0) - pair(0),
            pair(1),
            speed(2),
            f64::from(dot(&b.bridge, &b.delta) * b.scale),
            b.contact_time * 1000.,
            b.rebound,
            self.piano.keys[i].hammer_mass * 1000.,
        ]
    }
    pub fn omit_panel(&mut self, j: usize) {
        for b in &mut self.banks {
            b.projection[j] = 0.;
        }
        self.piano.readout[j] = 0.;
    }
    /// Remove a modal bridge link in both directions and its static load.
    pub fn omit_link(&mut self, key: u8, i: usize) {
        let b = &mut self.banks[usize::from(key - 21)];
        for j in [i, i + K] {
            if j < N && b.spring[j] > 0. {
                b.correction -= b.bridge[j] * b.contact[j] / b.spring[j];
                b.bridge[j] = 0.;
                b.contact[j] = 0.;
            }
        }
        self.piano.keys[usize::from(key - 21)].string.bridge[i] = 0.;
    }
}

#[cfg(test)]
mod study_tests {
    use super::*;
    #[test]
    fn groups_and_restoration() {
        let mut p = Live::new(48000, 2., 1.).unwrap();
        assert!(p.registers(7));
        assert!(!p.study(512));
        let play = |p: &mut Live| {
            p.reset();
            for k in [24, 46, 62, 86, 99] {
                p.note_on(k, 100);
            }
            let mut y = vec![[0.; 3]; 4800];
            p.process(&mut y);
            assert!(y.iter().flatten().all(|x| x.abs() < 1.));
            y
        };
        let reference = play(&mut p);
        for mask in [1, 2, 4, 8, 16, 32, 64, 128, 256, 479, 511] {
            assert!(p.study(mask));
            let y = play(&mut p);
            assert!(reference != y, "{mask}");
            assert!(p.study(0));
            assert!(reference == play(&mut p), "restore {mask}");
        }
    }
    #[test]
    fn repeated_extremes_and_silence() {
        for rate in [44100, 48000, 96000] {
            let mut p = Live::new(rate, 2., 1.).unwrap();
            p.registers(7);
            p.study(511);
            p.action(1., 1., 1.);
            let mut y = vec![[0.; 3]; (rate / 24) as usize];
            for j in 0..20 {
                p.set_environment(35., 80., 96., if j % 2 == 0 { 440 } else { 442 })
                    .unwrap();
                p.control(64, 127);
                p.control(67, if j % 2 == 0 { 127 } else { 0 });
                for k in 21..=108 {
                    p.note_on(k, 127);
                }
                p.process(&mut y);
                assert!(
                    y.iter().flatten().all(|x| x.abs() < 2.),
                    "{rate} iteration {j}"
                );
                for k in 21..=108 {
                    p.release(k, 127);
                }
            }
            p.control(120, 0);
            p.process(&mut y);
            assert!(y.iter().flatten().all(|x| *x == 0.));
        }
    }
    #[test]
    fn pitch_centre_and_silent_keys() {
        let mut p = Live::new(48000, 2., 1.).unwrap();
        p.registers(7);
        p.study(511);
        let mut y = vec![[0.; 3]; 7000];
        p.note_on(60, 0);
        p.process(&mut y);
        assert!(y.iter().flatten().all(|x| *x == 0.));
        p.note_on(48, 87);
        p.process(&mut y);
        assert!(p.banks[39].x[0].abs() > 1e-9);
        assert_eq!(Scale::stretch(69), 1.);
        for k in 49..=108 {
            let b = &p.banks[k - 21];
            let f = |g: f32| (0.5 * f64::from(g).sqrt()).asin() / (PI * p.dt);
            let centre = (f(b.spring[0]) * f(b.spring[K]) * f(b.side.third_spring())).cbrt();
            let target = 440. * 2f64.powf((k as f64 - 69.) / 12.) * Scale::stretch(k as u8);
            assert!((centre / target - 1.).abs() < 1e-6);
        }
    }
}

#[cfg(feature = "motion-probe")]
impl Live {
    pub fn bass_bridge_trial(&mut self, mass: f64, height: f64, span: f64) {
        assert!(
            (0.4..=1.6).contains(&mass)
                && (0.025..=0.05).contains(&height)
                && (0.03..=0.08).contains(&span)
        );
        self.body.bridge(self.dt, mass, height, span);
    }
    pub fn bridge_outputs(&self) -> [f32; 2] {
        self.body.bridges()
    }
}
