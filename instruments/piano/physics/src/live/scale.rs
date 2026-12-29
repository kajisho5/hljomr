//! EXP52. A hypothetical scale, SI units. No sampled excitation.
use super::{Bank, K, Key, Knock, PI, ease};
pub(super) const BASS: u16 = 1;
pub(super) const UNISON: u16 = 2;
const POINT: u16 = 4;
const STIFF: u16 = 8;
const LOSS: u16 = 16;
pub(super) const DUPLEX: u16 = 32;
pub(super) const ACTION: u16 = 64;
pub(super) const BODY: u16 = 128;
pub(super) const FIELD: u16 = 256;

#[derive(Clone, Copy, Default)]
pub struct Scale {
    pub length: f64,
    pub core: f64,
    pub outer: f64,
    pub layers: u8,
    pub tension: f64,
    pub rigidity: f64,
    pub location: f64,
    pub width: f64,
    pub bare: f64,
    pub strings: u8,
    pub pitch: f64,
}
impl Scale {
    pub fn model(key: u8) -> Self {
        Self::gauged(key, 1., 1.)
    }
    pub(super) fn gauged(key: u8, gauge: f64, wrap: f64) -> Self {
        assert!((21..=108).contains(&key));
        // Interpolate length logarithmically and gauge linearly between anchors.
        let knots: [(u8, f64, f64); 8] = [
            (21, 2.045, 1.32),
            (31, 1.74, 1.18),
            (40, 1.38, 1.09),
            (48, 1.12, 1.04),
            (60, 0.675, 0.98),
            (72, 0.352, 0.925),
            (96, 0.097, 0.82),
            (108, 0.051, 0.78),
        ];
        let row = knots.windows(2).find(|a| key <= a[1].0).unwrap();
        let (a, l, d) = row[0];
        let (b, ll, dd) = row[1];
        let t = f64::from(key - a) / f64::from(b - a);
        let length = l * (ll / l).powf(t);
        let core = (d + t * (dd - d)) * 0.001 * gauge;
        let bare = 0.017 + 0.009 * length;
        let layers = if key < 32 {
            2
        } else if key < 49 {
            1
        } else {
            0
        };
        let mut outer = core;
        let area = |d: f64| PI * d * d / 4.;
        let mut density = area(core) * 7850.;
        let pitch = if layers == 0 {
            0.
        } else {
            wrap * 0.001 * (0.13 + 0.031 * f64::from(49 - key)) / f64::from(layers)
        };
        for _ in 0..layers {
            let wire = pitch * 0.97;
            let helix = (PI * (outer + wire)).hypot(pitch) / pitch;
            density += area(wire) * 8960. * helix * (1. - 2. * bare / length);
            outer += 2. * wire;
        }
        let f = 440. * 2f64.powf((f64::from(key) - 69.) / 12.);
        let tension = (2. * length * f).powi(2) * density;
        let rigidity = PI.powi(3) * 2e11 * core.powi(4) / (64. * tension * length * length);
        let location = 0.123 - 0.059 * ease((f64::from(key) - 67.) / 41.);
        let width = 0.0039 - 0.0021 * ease((f64::from(key) - 28.) / 80.);
        Self {
            length,
            core,
            outer,
            layers,
            tension,
            rigidity,
            location,
            width,
            bare,
            strings: if key < 31 {
                1
            } else if key < 49 {
                2
            } else {
                3
            },
            pitch,
        }
    }
    // Match the second partial of the lower note, with a compromise toward 2:1.
    pub fn stretch(key: u8) -> f64 {
        let mut f = 1.;
        let mut k = 69;
        let ratio = |k| {
            let b = Self::model(k).rigidity;
            ((1. + 4. * b) / (1. + b)).powf(0.35)
        };
        let mut interval = |lo: u8, hi: u8| {
            let mut start = lo;
            while start < hi {
                let end = (start + 12).min(hi);
                f *= ratio(start).powf(f64::from(end - start) / 12.);
                start = end;
            }
        };
        if key >= k {
            interval(k, key);
            f
        } else {
            k = key;
            interval(k, 69);
            1. / f
        }
    }
    pub(super) fn apply(&self, key: &mut Key, mask: u16, wear: f32, treble: bool) {
        let midi = key.midi;
        let a = f64::from(midi);
        let high = ease((a - 72.) / 12.);
        let low = if mask & BASS != 0 {
            1. - ease((a - 42.) / 12.)
        } else {
            0.
        };
        let s = &mut key.string;
        let b0 = 0.00018
            + if treble {
                0.0015 * high * ease((a - 72.) / 36.)
            } else {
                0.
            };
        let kappa = if mask & STIFF != 0 { 1. } else { low };
        let rigidity = b0 + kappa * (self.rigidity - b0);
        let stretch = if mask & STIFF != 0 {
            Self::stretch(midi)
        } else {
            1.
        };
        let width = self.width * (1. + 0.4 * f64::from(wear));
        let cap = ease((a - 66.) / 6.);
        let wound = self.outer / self.core - 1.;
        let mass = self.tension / (8. * (440. * 2f64.powf((a - 69.) / 12.)).powi(2) * self.length);
        // Effective modal mass includes the reduced bridge participation.
        let ratio = (mass / s.mass).clamp(0.55, 1.65);
        s.mass *= 1. + low * (ratio - 1.);
        if mask & ACTION != 0 {
            key.hammer_mass *= 1.15 - 0.31 * ease((a - 25.) / 77.);
        }
        for i in 0..K {
            let n = (i + 1) as f64;
            if s.w2[i] == 0. {
                continue;
            }
            // A compliant termination reduces the upper frequencies. The two
            // unwound ends give a mode-dependent mass correction.
            let end = (0.00009 - 0.000058 * cap) * (n - 1.);
            let bare = low
                * 0.003
                * wound
                * ((PI * n * self.bare / self.length).sin().powi(2)
                    - (PI * self.bare / self.length).sin().powi(2));
            let ratio = (stretch * (1. - kappa * end + bare)).powi(2) * (1. + rigidity * n * n)
                / (1. + rigidity)
                * (1. + b0)
                / (1. + b0 * n * n);
            s.w2[i] *= ratio;
            if i < 2 {
                s.split[i] *= ratio;
            }
            let hz = s.w2[i].sqrt() / (2. * PI);
            let band = if mask & STIFF != 0 {
                1. - ease((hz - 15000.) / 3000.)
            } else {
                1.
            };
            if band == 0. {
                s.w2[i] = 0.;
                s.bridge[i] = 0.;
                s.strike[i] = 0.;
                if i < 2 {
                    s.split[i] = 0.;
                }
                continue;
            }
            if mask & POINT != 0 {
                let x = PI * n * width / (2. * self.length);
                s.strike[i] = (PI * n * self.location).sin() * x.sin() / x;
            }
            s.strike[i] *= band;
            s.bridge[i] *= band;
            s.damping[i] += low * wound * (0.018 + 0.001 * n * n);
            if mask & LOSS != 0 {
                s.damping[i] += high * (0.10 * n * n + 0.000045 * hz - 0.4 * cap);
            }
            if mask & ACTION != 0 {
                s.pad[i] *= 1.08 - 0.22 * cap + 0.06 * (n * 1.73).cos();
            }
        }
    }
}

// Additional independent degrees of freedom. The transverse third string
// returns force to the same bridge. The orthogonal and duplex pickups are
// one-way reductions. Spring constants are prewarped for the output rate.
#[derive(Default)]
pub(super) struct Satellites {
    pub(super) x: [f32; 4],
    pub(super) v: [f32; 4],
    pub(super) g: [f32; 4],
    pub(super) loss: [f32; 4],
    hit: [f32; 4],
    pub(super) load: [f32; 4],
    pub(super) return_gain: f32,
    pub(super) last: f32,
    pub(super) delayed: f32,
    pub(super) pan: f32,
}
impl Satellites {
    #[cfg(test)]
    pub fn third_spring(&self) -> f32 {
        self.g[0]
    }
    pub(super) fn rotate_hit(&mut self, angle: f32) {
        let (s, c) = angle.sin_cos();
        let (a, b) = (self.hit[0], self.hit[1]);
        self.hit[0] = a * c - b * s;
        self.hit[1] = a * s + b * c;
    }
    pub fn offset_hit(&mut self, middle: f32) {
        self.hit[0] *= 1. - 0.14 * middle;
    }
    pub fn tune(&mut self, k: &Key, b: &mut Bank, dt: f64, mask: u16) {
        let s = &k.string;
        let f = (s.w2[0].powi(2) - s.split[0].powi(2)).sqrt().sqrt() / (2. * PI);
        self.pan = ease((f64::from(k.midi) - 41.) / 44.) as f32;
        let triple = mask & UNISON != 0 && k.midi >= 49;
        // Shift both members up slightly, balance the geometric centre
        // with the third string. Use the actual capped unison spread.
        let r = (s.split[0] / s.w2[0]).atanh() * 0.105;
        let hz = [f * (-1.5 * r).exp(), f * 1.0017, f * 2.035, f * 3.107];
        let mass = s.mass * 1.013;
        let strength = s.bridge[0] * 0.94;
        self.return_gain = 0.;
        if triple {
            self.return_gain = (strength / 3.) as f32;
            b.correction -= (s.bridge[0].powi(2) * s.w2[0]
                / (s.mass * (s.w2[0].powi(2) - s.split[0].powi(2)))
                / 3.) as f32;
            b.correction += (strength.powi(2) / (3. * mass * (2. * PI * hz[0]).powi(2))) as f32;
            for j in [0, K] {
                b.bridge[j] *= 2. / 3.;
            }
        }
        for i in 0..4 {
            let enabled = match i {
                0 => triple,
                1 => mask & UNISON != 0,
                _ => mask & DUPLEX != 0 && k.midi >= 60,
            };
            let w = 2. * PI * hz[i];
            let g = 4. * (w * dt * 0.5).sin().powi(2);
            let c = if enabled {
                g / (mass * w * w)
            } else {
                self.x[i] = 0.;
                self.v[i] = 0.;
                0.
            };
            self.g[i] = g as f32;
            self.load[i] = (c * strength * [1., 0.095, 0.34, -0.20][i]) as f32;
            self.hit[i] = (c * s.strike[0] / dt * [1., 0.04, 0.19, -0.13][i]) as f32;
            self.loss[i] =
                (2. * dt * [s.damping[0] * 0.93, s.damping[0] * 0.58, 12., 23.][i]) as f32;
        }
    }
    // The duplex modes are driven resonators, not copies of the main
    // strings. Move their pitches partway towards the dispersive partials.
    pub fn segments(&mut self, p: super::grand::Profile, k: &Key, dt: f64) {
        let t = super::grand::Profile::high(k.midi);
        if t == 0. {
            return;
        }
        let s = &k.string;
        let base = (s.w2[0].powi(2) - s.split[0].powi(2)).sqrt().sqrt();
        for (j, term, ratio) in [(2, 189, 2.035), (3, 190, 3.107)] {
            if !p.on(term) || s.w2[j - 1] <= 0. {
                continue;
            }
            let w0 = base * ratio;
            let w = w0 + 0.72 * t * (s.w2[j - 1].sqrt() - w0);
            let g = 4. * (w * dt * 0.5).sin().powi(2);
            let c = (g / self.g[j] as f64 * (w0 / w).powi(2)) as f32;
            self.g[j] = g as f32;
            self.hit[j] *= c;
            self.load[j] *= c;
            self.loss[j] *= 1. - 0.24 * t as f32;
        }
        if p.on(191) {
            // Slower orthogonal decay and a small transfer into the tail.
            self.hit[1] *= 1. + 0.65 * t as f32;
            self.loss[1] *= 1. - 0.21 * t as f32;
        }
        if p.on(193) {
            self.hit[0] *= 1. - 0.12 * t as f32;
        }
    }
    #[inline(always)]
    pub fn reaction(&self) -> f32 {
        self.x[0] * self.return_gain
    }
    #[inline(always)]
    pub fn advance(&mut self, xb: f32, impulse: f32, pad: f32, soft: f32, base: f32) -> f32 {
        let input = [self.delayed * (1. - soft), impulse, impulse, impulse];
        self.delayed = self.last;
        self.last = impulse;
        for i in 0..4 {
            let a = self.load[i] * xb + self.hit[i] * input[i] - self.g[i] * self.x[i];
            let drag = self.loss[i] + if i < 2 { pad } else { 0. };
            self.v[i] += a - drag * (self.v[i] + 0.5 * a);
            self.x[i] += self.v[i];
        }
        let third = if self.return_gain != 0. {
            (self.v[0] - base) / 3.
        } else {
            0.
        };
        third + 0.28 * self.v[1] + 0.32 * (self.v[2] + self.v[3])
    }
    pub fn pan(&self) -> f32 {
        self.pan
    }
    pub fn clear(&mut self) {
        self.x.fill(0.);
        self.v.fill(0.);
        self.last = 0.;
        self.delayed = 0.;
    }
}

// Coupled readouts of the bass bridge, long bridge, plate, rim, foot,
// cavity and upper board. Velocity outputs normalized to resonant bandwidth.
pub(super) struct Body {
    modes: [Knock; 12],
    loss: f64,
}
impl Body {
    pub fn new(dt: f64) -> Self {
        let hz = [
            126., 266., 432., 224., 72., 154., 1370., 1930., 2610., 3810., 5730., 8290.,
        ];
        let modes =
            std::array::from_fn(|i| Knock::new(dt, hz[i], if i < 6 { 0.074 } else { 0.009 }));
        Self { modes, loss: 1. }
    }
    pub fn tune(&mut self, dt: f64, humidity: f64, hours: f64, load: f64) {
        // Grain and cross-grain stiffness (Pa), rib pitch, plate taper
        // and crown enter the upper-mode Rayleigh approximation.
        let moisture = (humidity - 50.) / 50.;
        self.loss = 1. + 0.31 * moisture * (1. - (-hours / 9.).exp());
        let swell = 1. + 0.014 * moisture * (1. - (-hours / 48.).exp());
        let nominal = Self::new(dt);
        for (i, m) in self.modes.iter_mut().enumerate().skip(6) {
            let u = (i - 6) as f64 / 5.;
            let e = 11e9 * (1. - u) + 0.88e9 * u;
            let rib = 0.132 + 0.018 * (u * 11.).cos();
            let thickness = 0.0085 - 0.0015 * u;
            let crown = 0.009 * (1. - u * u);
            let ratio = (e / 8e9).sqrt() * (0.14 / rib).powi(2) * thickness / 0.008
                * swell
                * (1. + crown * load);
            m.g = (4.
                * (((nominal.modes[i].g as f64).sqrt() * 0.5).asin() * ratio)
                    .sin()
                    .powi(2)) as f32;
            m.drag = (-2. * dt * self.loss / 0.009).exp() as f32;
        }
    }
    pub fn sample(&mut self, low: f32, high: f32, impact: f32) -> f32 {
        let mut drive = [
            low,
            high,
            0.,
            0.,
            0.,
            0.,
            high,
            low - high,
            high,
            high + low,
            -high,
            high,
        ];
        let mut out = 0.;
        for (i, m) in self.modes.iter_mut().enumerate() {
            if i >= 6 {
                drive[i] += impact;
            }
            m.v += drive[i] * (1. - m.drag);
            let v = m.sample();
            match i {
                0 => {
                    drive[1] += 0.21 * v;
                    drive[2] = v;
                }
                1 => {
                    drive[2] -= v;
                    drive[3] = v;
                }
                2 => drive[3] += 0.25 * v,
                3 => {
                    drive[4] = v;
                    drive[5] = v + low - high;
                }
                _ => (),
            }
            out += v * if i < 6 { 0.19 } else { 0.43 };
        }
        out
    }
    pub fn clear(&mut self) {
        for m in &mut self.modes {
            m.clear();
        }
    }
}

#[cfg(feature = "motion-probe")]
impl Body {
    // Reduced cantilever K proportional to h^3 / span^3. Probe only.
    pub(super) fn bridge(&mut self, dt: f64, mass: f64, height: f64, span: f64) {
        let ratio = (height / 0.035 * 0.055 / span).powf(1.5) * (0.8 / mass).sqrt();
        self.modes[0] = Knock::new(dt, 126. * ratio, 0.074);
    }
    pub(super) fn bridges(&self) -> [f32; 2] {
        [self.modes[0].v, self.modes[1].v]
    }
}

impl Satellites {
    pub fn short_segments(&mut self, factor: f32) {
        // Only the feed-forward duplex resonators.
        for i in 2..4 {
            self.hit[i] *= factor;
            self.load[i] *= factor;
        }
    }
}
