//! One physical voice per instance. All mode allocation happens at note setup.
//! The isolated reference strike is intentionally separate from a DAW or GUI.
#![forbid(unsafe_code)]
use std::f64::consts::{PI, TAU};

#[derive(Clone, Copy, Debug)]
enum Model {
    Bow {
        open: &'static [u8],
        contact: f64,
        friction: f64,
        body: f64,
        air: f64,
    },
    Pluck {
        point: f64,
        loss: f64,
        stiffness: f64,
        pair: f64,
        pickup: f64,
        buzz: f64,
        body: f64,
    },
    Pipe {
        driver: Driver,
        brightness: f64,
        breath: f64,
        formant: f64,
        attack: f64,
        detune: f64,
    },
    Strike {
        material: Material,
        ratios: &'static [f64],
        decay: f64,
        contact_ms: f64,
        sweep: f64,
        rattle: f64,
    },
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Driver {
    Jet,
    Single,
    Double,
    Cylinder,
    Lip {
        hand: f64,
        bell_mm: u16,
        cup_hz: u16,
        opening: u16,
    },
    Free,
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Material {
    Membrane,
    Metal,
    Wood,
    Plate,
    Tine,
    Rotor,
}
#[derive(Clone, Copy, Debug)]
struct Setup {
    code: &'static str,
    midi: u8,
    gain: f64,
    model: Model,
}
#[derive(Clone, Copy, Debug)]
pub struct Instrument {
    pub name: &'static str,
    setup: Setup,
}
include!(concat!(env!("OUT_DIR"), "/bank.rs"));
impl Instrument {
    pub fn midi(&self) -> u8 {
        self.setup.midi
    }
    pub fn code(&self) -> &'static str {
        self.setup.code
    }
    pub fn family(&self) -> &'static str {
        match self.setup.model {
            Model::Bow { .. } => "bow",
            Model::Pluck { .. } => "pluck",
            Model::Pipe { driver, .. } => match driver {
                Driver::Jet => "jet",
                Driver::Single => "single-reed",
                Driver::Double => "double-reed",
                Driver::Cylinder => "cylindrical-reed",
                Driver::Lip { .. } => "lip",
                Driver::Free => "free-reed",
            },
            Model::Strike { material, .. } => match material {
                Material::Membrane => "membrane",
                Material::Metal => "metal",
                Material::Wood => "wood",
                Material::Plate => "plate",
                Material::Tine => "tine",
                Material::Rotor => "rotor",
            },
        }
    }
    /// MIDI is sounding pitch for strings and winds. For untuned percussion
    /// it scales the lowest mode. Touch varies excitation, not the master gain.
    pub fn start(&self, rate: u32, midi: u8, touch: f64) -> Result<Voice, &'static str> {
        if !(44100..=96000).contains(&rate)
            || !(24..=96).contains(&midi)
            || !(0.0..=1.0).contains(&touch)
        {
            return Err("rate 44100..96000, MIDI 24..96, touch 0..1");
        }
        let hz = 440. * 2f64.powf((midi as f64 - 69.) / 12.);
        let mut v = Voice {
            rate: rate as f64,
            hz,
            touch,
            model: self.setup.model,
            gain: self.setup.gain,
            modes: Vec::with_capacity(match self.setup.model {
                Model::Pluck { pair, .. } if pair != 0. => 72,
                Model::Pluck { .. } => 36,
                Model::Strike { ratios, .. } => ratios.len(),
                _ => 0,
            }),
            resonances: Vec::with_capacity(match self.setup.model {
                Model::Pipe { .. } => 15,
                Model::Bow { .. } => 7,
                Model::Pluck { .. } => 3,
                Model::Strike { .. } => 1,
            }),
            drivers: [Rotor::default(); 2],
            seed: self.code().bytes().fold(u32::from(midi) + 1, |acc, b| {
                acc.wrapping_mul(16777619) ^ u32::from(b)
            }),
            rng: 0,
            noise: 0.,
            level: 0.,
            time: 0,
            release: None,
            bow: None,
            prev: 0.,
            dc: 0.,
            pole: 1. - (-TAU * 12. / rate as f64).exp(),
            attack: 0.,
            glide: 1.,
            tremolo: Rotor::default(),
            pulse: contact::Pulse::default(),
            bell: 0.,
            hand_pole: 0.,
            hand_loss: 0.,
            hand_state: 0.,
            bell_pole: 0.,
            pressure: 0.,
            feedback: 0.,
            scatter_scale: 0.,
            exchange_cos: 0.,
            response: 0.,
            exchange_sin: 0.,
            damping: 1.,
            contact: 0.,
        };
        v.rng = v.seed;
        v.prepare();
        Ok(v)
    }
}

// Exact damped rotation of a modal state. An impulse changes velocity.
// Use the same state for interpolation between strike and sustained drive.
#[derive(Default, Clone, Copy)]
struct Rotor {
    x: f64,
    y: f64,
    c: f64,
    s: f64,
}
impl Rotor {
    fn new(rate: f64, hz: f64, decay: f64) -> Self {
        let (s, c) = (TAU * hz / rate).sin_cos();
        let loss = (-1. / (decay * rate)).exp();
        Self {
            x: 0.,
            y: 0.,
            s: s * loss,
            c: c * loss,
        }
    }
    fn tick(&mut self, force: f64) -> f64 {
        let v = self.y + force;
        (self.x, self.y) = (self.c * self.x + self.s * v, self.c * v - self.s * self.x);
        self.x
    }
}
struct Mode {
    state: Rotor,
    weight: f64,
    start: u64,
    damper: f64,
}
struct Body {
    state: Rotor,
    gain: f64,
}
impl Body {
    fn new(rate: f64, hz: f64, q: f64, gain: f64) -> Self {
        let decay = q / (PI * hz);
        Self {
            state: Rotor::new(rate, hz, decay),
            gain: gain * 2. / (rate * decay),
        }
    }
    fn tick(&mut self, force: f64) -> f64 {
        self.state.tick(force);
        self.state.y * self.gain
    }
}

pub struct Voice {
    rate: f64,
    hz: f64,
    touch: f64,
    model: Model,
    gain: f64,
    modes: Vec<Mode>,
    resonances: Vec<Body>,
    drivers: [Rotor; 2],
    seed: u32,
    rng: u32,
    noise: f64,
    level: f64,
    time: u64,
    release: Option<u64>,
    bow: Option<bow::StringPair>,
    prev: f64,
    dc: f64,
    pole: f64,
    attack: f64,
    glide: f64,
    tremolo: Rotor,
    pulse: contact::Pulse,
    bell: f64,
    hand_pole: f64,
    hand_loss: f64,
    hand_state: f64,
    bell_pole: f64,
    pressure: f64,
    feedback: f64,
    scatter_scale: f64,
    exchange_cos: f64,
    response: f64,
    exchange_sin: f64,
    damping: f64,
    contact: f64,
}
mod bow;
mod contact;
mod pipe;
mod struck;
impl Voice {
    fn prepare(&mut self) {
        match self.model {
            Model::Bow {
                open,
                contact,
                friction,
                body,
                air,
            } => {
                self.bow = Some(bow::StringPair::new(
                    self.rate, self.hz, contact, friction, open,
                ));
                for (f, q, g) in [
                    (air, 9., 0.8),
                    (body, 13., 1.),
                    (body * 1.24, 10., 0.7),
                    (body * 1.88, 8., 0.55),
                    (body * 3.1, 5., 0.5),
                    (body * 5.4, 3., 0.8),
                    (body * 7.3, 4., 0.3),
                ] {
                    self.resonances.push(Body::new(self.rate, f, q, g));
                }
            }
            Model::Pipe { .. } => self.prepare_pipe(),
            Model::Pluck { .. } => self.prepare_pluck(),
            Model::Strike { .. } => self.prepare_strike(),
        }
    }
    /// Stop feeding energy. A released voice still has a natural tail.
    pub fn release(&mut self) {
        self.release.get_or_insert(self.time);
    }
    /// Mute a ringing body by adding modal loss, independent of note-off.
    /// Applies only to plucked and struck instruments.
    pub fn damp(&mut self, amount: f64) -> Result<(), &'static str> {
        if !(0.0..=1.).contains(&amount)
            || !matches!(self.model, Model::Strike { .. } | Model::Pluck { .. })
        {
            return Err("use 0..1 for a struck or plucked voice");
        }
        self.damping = (-amount * 54. / self.rate).exp();
        Ok(())
    }
    pub fn render(&mut self, block: &mut [f32]) {
        for x in block {
            *x = self.sample();
        }
    }
    /// New pressure or bow target, smoothed at the existing driver rate.
    /// A zero target pauses the drive without freezing the returning waves.
    pub fn effort(&mut self, amount: f64) -> Result<(), &'static str> {
        if self.release.is_some()
            || !(0.0..=1.).contains(&amount)
            || !matches!(self.model, Model::Bow { .. } | Model::Pipe { .. })
        {
            return Err("use 0..1 on a held bowed or wind instrument");
        }
        self.touch = amount;
        Ok(())
    }
    /// Set a reproducible attack number before the first sample. Vary this
    /// on repeats to avoid locking turbulence to the preceding attack.
    pub fn variation(&mut self, attack: u32) -> Result<(), &'static str> {
        if self.time != 0 {
            return Err("set variation before rendering");
        }
        self.rng = self.seed ^ attack.wrapping_mul(0x9e3779b9);
        Ok(())
    }
    pub fn sample(&mut self) -> f32 {
        protect(self.raw_sample()) as f32
    }
    /// Pre-protection diagnostic. Advances the voice by one sample.
    pub fn raw_sample(&mut self) -> f64 {
        if self.touch == 0. && self.time == 0 {
            return 0.;
        }
        self.rng = self.rng.wrapping_mul(1664525).wrapping_add(1013904223);
        let n = self.rng as i32 as f64 / 2147483648.;
        self.noise += 0.23 * (n - self.noise);
        let value = match self.model {
            Model::Bow { .. } => {
                let b = self.bow.as_mut().unwrap();
                let raw = b.tick(self.release.is_none(), self.touch, self.noise);
                let body: f64 = self.resonances.iter_mut().map(|m| m.tick(raw)).sum();
                0.20 * raw + body
            }
            Model::Pipe { .. } => self.pipe(),
            Model::Pluck { .. } => self.pluck(),
            Model::Strike { .. } => self.strike(n),
        };
        self.time += 1;
        // Suppress static bow and nonlinear pickup offsets before radiation.
        self.dc += self.pole * (value - self.dc);
        (value - self.dc) * self.gain
    }
}

// A continuous slope at the knee, bounded even after f32 rounding.
fn protect(x: f64) -> f64 {
    let excess = x.abs() - 0.9;
    if excess <= 0. {
        x
    } else {
        (0.9 + excess / (1. + 10.1 * excess)).copysign(x)
    }
}
