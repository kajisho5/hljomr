//! Nocturne piano research engine. All modes and transfer coefficients are
//! allocated before playback. One panel and one base per instrument.
#![forbid(unsafe_code)]
use std::f64::consts::PI;
pub mod climate;
mod fixture;
#[cfg(feature = "live")]
pub mod live;
#[cfg(feature = "motion-probe")]
pub mod motion;
#[cfg(feature = "motion-probe")]
pub mod transfer;
pub use fixture::Fixture;
const K: usize = 14;
const J: usize = 9;
const PAIRED: usize = 2;

#[derive(Clone, Copy)]
struct Voicing<'a> {
    climate: climate::Scales,
    overrides: &'a [(u8, [f64; PAIRED])],
    cents: f64,
    coupling: f64,
}

const PANEL: [f64; J] = [108., 181., 242., 288., 371., 481., 565., 765., 1140.];
pub type Frame = [f64; 8];

#[derive(Default, Clone, Copy)]
struct Mode {
    x: f64,
    v: f64,
    w: f64,
    m: f64,
    d: f64,
    c: f64,
    h: f64,
    b: f64,
}
impl Mode {
    #[inline(always)]
    fn step(&mut self, f: f64, dt: f64, loss: f64) {
        self.v = (self.v + dt * (f / self.m - self.w * self.w * self.x))
            / (1. + 2. * dt * (self.d + loss));
        self.x += dt * self.v;
    }
    fn clear(&mut self) {
        self.x = 0.;
        self.v = 0.;
    }
}

#[derive(Clone, Copy)]
struct Stroke {
    start: f64,
    end: f64,
    hit: f64,
    stiffness: f64,
    tick: u64,
}
impl Stroke {
    fn new(start: f64, end: f64, hit: f64, dt: f64) -> Self {
        Self {
            start,
            end,
            hit,
            stiffness: 1.6e9,
            tick: (start / dt).round() as u64,
        }
    }
}
// Separate mode arrays permit independent updates without changing summation order.
// Entries outside the frequency limit have zero hammer and bridge coupling.
#[derive(Default)]
struct PartialBank {
    x: [f64; K],
    v: [f64; K],
    w2: [f64; K],
    damping: [f64; K],
    strike: [f64; K],
    bridge: [f64; K],
    pad: [f64; K],
    // Mean motion occupies x/v. Only the two lowest partials need
    // a second oscillator, driven by their difference in stiffness.
    split: [f64; PAIRED],
    dx: [f64; PAIRED],
    dv: [f64; PAIRED],
    mass: f64,
    loss_key: Option<f64>,
    divisors: [f64; K],
}
impl PartialBank {
    fn from_modes(r: &[Mode; K], count: usize) -> Self {
        let mut b = Self {
            mass: r[0].m,
            ..Self::default()
        };
        for (i, r) in r.iter().enumerate().take(count) {
            b.w2[i] = r.w * r.w;
            b.damping[i] = r.d;
            b.strike[i] = r.h;
            b.bridge[i] = r.c;
            b.pad[i] = 0.18 + r.b;
        }
        b
    }
    fn clear_motion(&mut self) {
        self.x.fill(0.);
        self.v.fill(0.);
        self.dx.fill(0.);
        self.dv.fill(0.);
    }

    #[inline(always)]
    fn update(&mut self, dt: f64, loss: f64, force: f64, weight: f64, xb: f64) {
        self.prepare_loss(dt, loss);
        self.integrate(dt, |m, i| {
            (m.strike[i] * force * weight + m.bridge[i] * xb) / m.mass
        });
    }

    #[inline(always)]
    fn prepare_loss(&mut self, dt: f64, loss: f64) {
        // dt is fixed for the life of this bank. All other inputs to the
        // damping term are static except the continuously moving damper.
        if self.loss_key != Some(loss) {
            for i in 0..K {
                self.divisors[i] = 1. + 2. * dt * (self.damping[i] + loss * self.pad[i]);
            }
            self.loss_key = Some(loss);
        }
    }

    #[inline(always)]
    fn integrate(&mut self, dt: f64, acceleration: impl Fn(&Self, usize) -> f64) {
        // The bridge and hammer supply equal accelerations to both halves.
        // Compute both restoring forces from the same pre-step positions.
        for i in 0..PAIRED {
            let drive = acceleration(self, i);
            let a = drive - self.w2[i] * self.x[i] - self.split[i] * self.dx[i];
            let b = -self.w2[i] * self.dx[i] - self.split[i] * self.x[i];
            self.v[i] = (self.v[i] + dt * a) / self.divisors[i];
            self.dv[i] = (self.dv[i] + dt * b) / self.divisors[i];
            self.x[i] += dt * self.v[i];
            self.dx[i] += dt * self.dv[i];
        }
        for i in PAIRED..K {
            let drive = acceleration(self, i);
            self.v[i] = (self.v[i] + dt * (drive - self.w2[i] * self.x[i])) / self.divisors[i];
            self.x[i] += dt * self.v[i];
        }
    }
}
struct Key {
    midi: u8,
    string: PartialBank,
    contact: [f64; J],
    correction: f64,
    bridge_scale: f64,
    radiation_gain: f64,
    hammer_mass: f64,
    felt_scale: f64,
    previous_gap: f64,
    pos: f64,
    speed: f64,
    env: f64,
    held: bool,
    captured: bool,
    stroke: Option<Stroke>,
    cut_until: u64,
}
impl Key {
    fn new(midi: u8, offset: f64, p: &[f64; 33], dt: f64, voicing: Option<Voicing<'_>>) -> Self {
        let expanded = voicing.is_some();
        let Voicing {
            climate,
            cents,
            coupling,
            overrides,
        } = voicing.unwrap_or(Voicing {
            climate: climate::Scales::REFERENCE,
            overrides: &[],
            cents: 0.,
            coupling: 1.,
        });
        let a = midi as f64;
        let f = 440. * 2f64.powf((a - 69.) / 12.);
        let length = 0.68 * (261.6256 / f).powf(0.73);
        let tension = 720.;
        let mass = tension / (8. * f * f * length);
        // Keep modal mass fixed under a small change in speaking length.
        let (dl, dtension, df) = climate.string(midi);
        let (length, tension, f) = (length * dl, tension * dtension, f * df);
        let mut string = [Mode::default(); K];
        let mut correction = 0.;
        // The geometric centre stays at the original tuning. Limit the
        // beat rate in the treble. The squared frequency ratios are reciprocal.
        let spreads = overrides
            .iter()
            .find(|(key, _)| *key == midi)
            .map_or([cents; PAIRED], |&(_, pair)| pair);
        let ratio_for = |spread: f64| {
            if expanded && midi >= 31 {
                2f64.powf((spread / 1200.).min(1. / (f * std::f64::consts::LN_2)))
            } else {
                1.
            }
        };
        let mut ratios = [ratio_for(spreads[0]); PAIRED];
        if spreads[1] != spreads[0] {
            ratios[1] = ratio_for(spreads[1]);
        }
        let means = ratios.map(|r| (r + 1. / r) * 0.5);
        let mut count = 0;
        for (i, r) in string.iter_mut().enumerate() {
            let j = (i + 1) as f64;
            r.m = mass;
            r.w = 2. * PI * f * j * ((1. + 0.00018 * j * j) / 1.00018).sqrt();
            // The additional keyboard model excludes modes above the output band.
            if expanded && (dt * r.w > 1.5 || r.w > 2. * PI * 18000.) {
                break;
            }
            r.d = 0.60 + 0.007 * j * j + 0.00005 * r.w;
            // Undamped treble strings otherwise ring through the new readout
            // long after pedal release. Taper intrinsic loss from C6 upward.
            if expanded {
                r.d += 0.17 * (a - 84.).max(0.);
            }
            r.h = (PI * j * (0.122 + 0.002 * offset)).sin() * (-0.00065 * j * j).exp();
            r.c = p[7] * tension * PI * j / length * if i % 2 == 0 { 1. } else { -1. };
            r.b = (PI * j * p[9]).sin().powi(2);
            // For large banks, complete the square in each string-panel potential.
            if expanded {
                // Mean static compliance of the two half-mass strings.
                let compliance = means.get(i).copied().unwrap_or(1.);
                correction += compliance * r.c * r.c / (r.m * r.w * r.w);
            }
            count += 1;
        }
        let mut bank = PartialBank::from_modes(&string, count);
        for i in 0..PAIRED {
            let ratio = ratios[i];
            bank.split[i] = bank.w2[i] * (ratio - 1. / ratio) * 0.5;
            bank.w2[i] *= means[i];
        }
        // The same contact projects panel displacement and returns bridge
        // force. This also scales the static correction by coupling squared.
        let contact = std::array::from_fn(|j| {
            coupling * (0.58 + j as f64 * (1.12 + 0.002 * (a - 48.))).cos()
        });
        Self {
            midi,
            string: bank,
            contact,
            correction,
            bridge_scale: length / (tension * PI),
            // Effective contact mass follows the modal mass on short strings.
            // Only the live keyboard uses the graded hammer and felt.
            hammer_mass: if expanded {
                0.009 * (mass / 0.004).min(1.)
            } else {
                0.009
            },
            previous_gap: 0.,
            felt_scale: 2f64.powf((a - 49.) / 9.),
            radiation_gain: 0.004 * (1. + 1.5 * ((53. - a) / 32.).clamp(0., 1.)),
            pos: 0.,
            speed: 0.,
            env: 1.,
            held: false,
            captured: false,
            stroke: None,
            cut_until: 0,
        }
    }
    fn clear(&mut self) {
        self.string.clear_motion();
        self.previous_gap = 0.;
        self.pos = 0.;
        self.speed = 0.;
        self.env = 1.;
        self.held = false;
        self.captured = false;
        self.cut_until = 0;
    }
}

/// Use Fixture::engine for historical comparisons. Use Piano::keyboard
/// for causal note input. The latter does not read any future events.
pub struct Piano {
    keys: Box<[Key]>,
    panel: [Mode; J],
    floor: Mode,
    readout: [f64; J],
    kb: f64,
    p: [f64; 33],
    dt: f64,
    tick: u64,
    sub: u32,
    rate: u32,
    pedal: f64,
    target: f64,
    sost: bool,
    soft: f64,
    scheduled: bool,
    bridge_prev: f64,
    felt_loss: f64,
}
impl Piano {
    fn prepare(
        rows: &[[f64; 5]],
        p: [f64; 33],
        rate: u32,
        sub: u32,
        voicing: Option<Voicing<'_>>,
    ) -> Self {
        let scheduled = voicing.is_none();
        let dt = 1. / (rate * sub) as f64;
        let climate = voicing.map_or(climate::Scales::REFERENCE, |v| v.climate);
        let panel = std::array::from_fn(|j| {
            let w = 2. * PI * PANEL[j] * climate.panel_frequency;
            Mode {
                w,
                m: (1.25 + 0.08 * j as f64) * climate.panel_mass,
                d: w * if scheduled {
                    0.022
                } else {
                    0.068 * climate.panel_loss
                },
                c: (j as f64 * 1.91 + 0.4).cos(),
                ..Mode::default()
            }
        });
        let floor = Mode {
            m: p[21],
            w: 2. * PI * p[22],
            d: p[23],
            ..Mode::default()
        };
        let mount = p[16] * p[17] / p[18];
        let kb = 1. / (1. / mount + 1. / p[19] + 1. / p[20]);
        let keys = rows
            .iter()
            .map(|r| {
                let mut k = Key::new(r[0] as u8, r[4], &p, dt, voicing);
                if scheduled {
                    k.stroke = Some(Stroke::new(r[1], r[2], r[3], dt));
                }
                k
            })
            .collect::<Vec<_>>()
            .into_boxed_slice();
        Self {
            keys,
            panel,
            floor,
            readout: std::array::from_fn(|j| (j as f64 * 0.85).cos()),
            kb,
            p,
            dt,
            tick: 0,
            sub,
            rate,
            pedal: 0.,
            target: 0.,
            sost: false,
            soft: p[29],
            scheduled,
            bridge_prev: 0.,
            felt_loss: 0.,
        }
    }
    /// Experimental 88-key bank. The fixed hammer travel is 12 ms after a press.
    pub fn keyboard(rate: u32) -> Result<Self, &'static str> {
        Self::voiced_keyboard(rate, 2., 1.)
    }
    /// Research keyboard with a dissipative felt contact. Zero preserves
    /// the reference response. Scale is dimensionless and uncalibrated.
    pub fn felt_keyboard(rate: u32, loss: f64) -> Result<Self, &'static str> {
        if !(0.0..=0.4).contains(&loss) {
            return Err("felt loss outside 0..0.4");
        }
        let mut piano = Self::keyboard(rate)?;
        piano.felt_loss = loss;
        Ok(piano)
    }
    /// Prepare a keyboard for a controlled comparison. The two lowest partials
    /// share this spread in cents (subject to the treble cap). Coupling scales
    /// the reciprocal contact with the panel, not the output level.
    pub fn voiced_keyboard(rate: u32, cents: f64, coupling: f64) -> Result<Self, &'static str> {
        Self::partial_keyboard(rate, cents, coupling, &[])
    }
    /// Override [fundamental, second partial] unison spreads for selected
    /// paired keys. This slice is only read during preparation.
    pub fn partial_keyboard(
        rate: u32,
        cents: f64,
        coupling: f64,
        overrides: &[(u8, [f64; PAIRED])],
    ) -> Result<Self, &'static str> {
        Self::prepare_keyboard(rate, cents, coupling, overrides, climate::Scales::REFERENCE)
    }
    fn prepare_keyboard(
        rate: u32,
        cents: f64,
        coupling: f64,
        overrides: &[(u8, [f64; PAIRED])],
        climate: climate::Scales,
    ) -> Result<Self, &'static str> {
        let mut seen = [false; 88];
        for &(key, spreads) in overrides {
            if !(31..=108).contains(&key)
                || seen[(key - 21) as usize]
                || !spreads.iter().all(|c| (0.0..=3.0).contains(c))
            {
                return Err("invalid or duplicate paired-key override");
            }
            seen[(key - 21) as usize] = true;
        }
        if !(0.0..=3.0).contains(&cents) || !(0.0..=1.0).contains(&coupling) {
            return Err("invalid unison spread or bridge coupling");
        }
        if !matches!(rate, 44100 | 48000 | 88200 | 96000 | 176400 | 192000) {
            return Err("unsupported sample rate");
        }
        let rows: [[f64; 5]; 88] = std::array::from_fn(|i| {
            let n = (21 + i) as f64;
            [n, 0., 0., 0., (n - 48.) / 12.]
        });
        let p = [
            48., 60., 0.08, 0.28, 0.55, 1.42, 1.65, 1., 0.045, 0.154, 0., 0.035, 1.42, 4., 5.,
            0.058, 1.2e6, 1., 0.62, 8e5, 2e6, 24., 83., 24., 0., 4., 5., 2.4, 0., 0., 50., 0.,
            0.42,
        ];
        Ok(Self::prepare(
            &rows,
            p,
            rate,
            176400u32.div_ceil(rate),
            Some(Voicing {
                climate,
                cents,
                coupling,
                overrides,
            }),
        ))
    }
    /// Fixed travel in the high-rate simulation, shared by scheduling and the host.
    fn travel_ticks(&self) -> u64 {
        (0.012 / self.dt).round() as u64
    }
    /// Frame containing the first substep of hammer motion in keyboard mode.
    /// Contact after this point depends on velocity and string displacement.
    pub fn hammer_latency(&self) -> usize {
        if self.scheduled {
            0
        } else {
            self.travel_ticks() as usize / self.sub as usize
        }
    }
    pub fn rate(&self) -> u32 {
        self.rate
    }
    pub fn frame(&self) -> u64 {
        self.tick / self.sub as u64
    }
    /// Finish an instrument-wide fade without rewinding the pedal or clock.
    /// New strikes can already be queued during the fade (travel is 12 ms).
    pub fn silence_resonance(&mut self) {
        if self.scheduled {
            return;
        }
        for k in &mut self.keys {
            k.string.clear_motion();
            k.previous_gap = 0.;
            k.pos = 0.;
            k.speed = 0.;
            k.cut_until = 0;
        }
        for mode in &mut self.panel {
            mode.clear();
        }
        self.floor.clear();
        self.bridge_prev = 0.;
    }

    pub fn reset(&mut self) {
        self.tick = 0;
        self.sost = false;
        self.pedal = 0.;
        self.target = 0.;
        self.soft = self.p[29];
        for k in &mut self.keys {
            k.clear();
            if !self.scheduled {
                k.stroke = None;
            }
        }
        for m in &mut self.panel {
            m.clear();
        }
        self.floor.clear();
        self.bridge_prev = 0.;
    }
    /// A force of zero lifts the damper silently, for sympathetic resonance tests.
    pub fn note_on(&mut self, midi: u8, force: f64) -> bool {
        if self.scheduled || !(21..=108).contains(&midi) || !(0.0..=1.0).contains(&force) {
            return false;
        }
        let start = self.tick + self.travel_ticks();
        let k = &mut self.keys[(midi - 21) as usize];
        k.held = true;
        k.cut_until = 0;
        k.stroke = Some(Stroke {
            start: start as f64 * self.dt,
            end: f64::INFINITY,
            hit: force * 4.,
            // Effective felt stiffness rises with compression. The treble
            // taper represents shorter, harder hammers. Both are provisional.
            stiffness: (2.1e8 + 1.9e9 * force * force) * k.felt_scale,
            tick: start,
        });
        true
    }
    /// True only while releasing the final finger would cancel this hammer.
    pub fn strike_pending(&self, midi: u8) -> bool {
        !self.scheduled
            && (21..=108).contains(&midi)
            && self.keys[(midi - 21) as usize]
                .stroke
                .is_some_and(|s| self.tick < s.tick)
    }
    pub fn note_off(&mut self, midi: u8) {
        if !self.scheduled && (21..=108).contains(&midi) {
            let k = &mut self.keys[(midi - 21) as usize];
            k.held = false;
            if k.stroke.is_some_and(|s| self.tick < s.tick) {
                k.stroke = None;
            }
        }
    }
    /// Cancel a hammer, including a pending strike. A remaining finger keeps
    /// the string moving. Never reset the shared panel, support or pedal.
    pub fn cut(&mut self, midi: u8) {
        if self.scheduled || !(21..=108).contains(&midi) {
            return;
        }
        let k = &mut self.keys[usize::from(midi - 21)];
        k.stroke = None;
        k.previous_gap = 0.;
        k.pos = 0.;
        k.speed = 0.;
        if !k.held {
            // Instant displacement removal excites the bridge. Add one full
            // damper for 120 ms instead, without changing the pedal trajectory.
            k.cut_until = self.tick + (0.120 / self.dt).round() as u64;
        }
    }
    /// Pedal travel below this point does not raise any damper.
    pub const DAMPER_START: f64 = 0.12;

    pub fn damper(&mut self, v: f64) {
        if !self.scheduled && v.is_finite() {
            self.target = v.clamp(0., 1.);
        }
    }
    pub fn soft(&mut self, v: f64) {
        if !self.scheduled && v.is_finite() {
            self.soft = v.clamp(0., 1.);
        }
    }
    pub fn sostenuto(&mut self, on: bool) {
        if self.scheduled || on == self.sost {
            return;
        }
        self.sost = on;
        for k in &mut self.keys {
            k.captured = on && k.held;
        }
    }
    /// No heap allocations, locks, file access or reset at buffer boundaries.
    pub fn process(&mut self, out: &mut [Frame]) {
        for frame in out {
            for _ in 1..self.sub {
                self.step();
            }
            *frame = self.step();
        }
    }
    #[inline]
    fn step(&mut self) -> Frame {
        let i = self.tick;
        self.tick += 1;
        let dt = self.dt;
        let t = i as f64 * dt;
        let p = &self.p;
        let mut capture = false;
        if self.scheduled {
            self.target = if (t >= p[11] && t < p[12]) || (t >= p[13] && t < p[14]) {
                p[10]
            } else {
                0.
            };
            capture = !self.sost && t >= p[25];
            if capture {
                self.sost = true;
            }
        }
        let old = self.pedal;
        self.pedal += (self.target - self.pedal).clamp(-dt / p[15], dt / p[8]);
        let travel = (self.pedal - old) / dt;
        let mech = p[24]
            * (0.07 * travel
                + if self.pedal == self.target && old != self.pedal {
                    (0.004 / dt).copysign(travel)
                } else {
                    0.
                });
        let mut reaction = [0.; J];
        let mut bridge = 0.;
        let mut radiation = 0.;
        let mut out = [0.; 8];
        let soft = self.soft;
        for (a, k) in self.keys.iter_mut().enumerate() {
            if self.scheduled {
                if let Some(s) = k.stroke {
                    k.held = t >= s.start - 0.012 && t < s.end;
                }
                if capture {
                    k.captured = k.held;
                }
                if t >= p[26] {
                    k.captured = false;
                }
            }
            let lift = if k.held || k.captured || k.midi >= 89 {
                1.
            } else {
                ((self.pedal - Self::DAMPER_START) / 0.75).clamp(0., 1.)
            };
            k.env += ((1. - lift) - k.env).clamp(-dt / 0.007, dt / 0.018);
            let mut xb = 0.;
            for j in 0..J {
                xb += k.contact[j] * self.panel[j].x;
            }
            let mut force = 0.;
            if let Some(s) = k.stroke {
                let u = t - s.start;
                if s.hit > 0. && i >= s.tick && u < 0.012 {
                    if i == s.tick {
                        k.speed = s.hit;
                        k.pos = -0.00035;
                        k.previous_gap = 0.;
                    }
                    let mut xh = 0.;
                    for m in 0..K {
                        xh += k.string.strike[m] * k.string.x[m] * (1. - 0.23 * soft);
                    }
                    force = if p[28] != 0. {
                        s.hit * 18. * (PI * (u / 0.0016).clamp(0., 1.)).sin().powi(2)
                    } else {
                        s.stiffness * (1. - 0.43 * soft) * (k.pos - xh).max(0.).powf(2.45)
                    };
                    if self.felt_loss > 0. {
                        let gap = (k.pos - xh).max(0.);
                        let speed = (gap - k.previous_gap) / dt;
                        // Dissipative loading and unloading. The rate term
                        // always does nonnegative work on the felt, and the
                        // force stays compressive throughout separation.
                        force *= 1. + self.felt_loss * speed / (1. + speed.abs());
                        k.previous_gap = gap;
                    }
                    k.speed -= dt * force / k.hammer_mass;
                    k.pos += dt * k.speed;
                }
            }
            let mut fb = 0.;
            for m in 0..K {
                fb += k.string.bridge[m] * k.string.x[m];
            }
            let mut loss = p[30] * (1. - 0.6 * p[31]) * k.env * k.env;
            if i < k.cut_until {
                loss += p[30];
            }
            k.string.update(dt, loss, force, 1. - 0.23 * soft, xb);
            // fb already contains the signed modal sum, scaled by T*pi/L.
            bridge += fb * k.bridge_scale;
            // A broadband contribution from every string keeps narrow
            // panel resonances from dominating a single key. Bridge slopes
            // of adjacent modes have opposite signs.
            radiation += k.radiation_gain * (k.string.v[0] - 0.35 * k.string.v[1]);
            fb -= k.correction * xb;
            if a < 2 {
                for m in 0..K {
                    out[1 + a] += k.string.strike[m] * k.string.v[m];
                }
                out[3 + a] = force;
            }
            for (value, contact) in reaction.iter_mut().zip(k.contact.iter()) {
                *value += contact * fb;
            }
        }
        let mut frame = 0.;
        for r in &self.panel {
            frame += r.x * r.c * 0.17;
        }
        let mount = self.kb * (frame - self.floor.x);
        self.floor.step(mount + p[32] * mech, dt, 0.);
        for (j, r) in self.panel.iter_mut().enumerate() {
            r.step(reaction[j] - mount * 0.17 * r.c, dt, 0.);
            out[0] += r.v * self.readout[j];
        }
        if !self.scheduled {
            // Approximate the missing high-frequency radiation without adding
            // panel modes. This observation does not feed back into the strings.
            let motion = (bridge - self.bridge_prev) / dt;
            self.bridge_prev = bridge;
            out[0] = 0.128 * out[0] + 0.00032 * motion + radiation;
        }
        out[5] = self.floor.v;
        out[6] = mech;
        out[7] = self.pedal;
        out
    }
}

#[cfg(test)]
#[test]
fn every_damper_tracks_depth_while_high_treble_stays_free() {
    // A held key must remain free even as the other dampers return.
    let mut piano = Piano::keyboard(48000).unwrap();
    let mut frames = vec![[0.; 8]; 4800];
    piano.note_on(60, 0.63);
    for cc in [0, 64, 127, 0] {
        piano.damper(f64::from(cc) / 127.);
        piano.process(&mut frames);
        assert!(frames.iter().flatten().all(|v| v.is_finite()));
        let mut controlled = 0;
        let mut free = 0;
        for key in &piano.keys {
            assert_eq!(key.held, key.midi == 60);
            if key.midi == 60 || key.midi >= 89 {
                assert_eq!(key.env, 0.);
                free += 1;
            } else {
                match cc {
                    0 => assert_eq!(key.env, 1.),
                    64 => assert!(key.env > 0. && key.env < 1.),
                    127 => assert_eq!(key.env, 0.),
                    _ => unreachable!(),
                }
                controlled += 1;
            }
        }
        assert_eq!((controlled, free), (67, 21));
        println!("CC64={cc}, unplayed damped range {controlled}, held 1, high treble 20");
    }
    piano.note_off(60);
    piano.process(&mut frames);
    assert_eq!(piano.keys.iter().filter(|k| k.env == 1.).count(), 68);
}

#[cfg(test)]
#[test]
fn cut_preserves_panel_pedal_and_other_strings() {
    let mut p = Piano::keyboard(48000).unwrap();
    p.damper(1.);
    p.note_on(60, 0.8);
    p.note_on(96, 0.7);
    p.process(&mut [[0.; 8]; 3000]);
    p.note_off(60);
    let panel = p.panel.map(|m| (m.x, m.v));
    let support = (p.floor.x, p.floor.v);
    let other = p.keys[96 - 21].string.v;
    let frame = p.frame();
    let target = &p.keys[60 - 21].string;
    let state = (target.x, target.v);
    assert_ne!(state.1, [0.; K]);
    assert_ne!(other, [0.; K]);
    p.cut(60);
    assert_eq!(p.frame(), frame);
    assert_eq!((p.pedal, p.target), (1., 1.));
    assert_eq!(p.panel.map(|m| (m.x, m.v)), panel);
    assert_eq!((p.floor.x, p.floor.v), support);
    let key = &p.keys[60 - 21];
    assert!(key.stroke.is_none());
    assert_eq!((key.string.x, key.string.v), state);
    assert_eq!(key.cut_until - p.tick, 5760 * u64::from(p.sub));
    assert_eq!(p.keys[96 - 21].string.v, other);
    // A different finger is still down, but the pending hammer belongs to the cut.
    p.note_on(96, 0.5);
    p.cut(96);
    assert!(p.keys[96 - 21].stroke.is_none());
    assert_eq!(p.keys[96 - 21].string.v, other);
    p.note_off(96);
    p.cut(96);
    assert!(p.keys[96 - 21].cut_until > p.tick);
    p.note_on(96, 0.6);
    assert_eq!(p.keys[96 - 21].cut_until, 0);
    p.reset();
    assert!(p.keys.iter().all(|k| k.cut_until == 0));
}

#[cfg(test)]
#[test]
fn cut_reduces_string_motion_under_full_pedal() {
    // Match the hosts' timing. Measure string kinetic energy separately from
    // the panel output over the last 20 ms of the 120 ms damping interval.
    fn measure(midi: u8, cut: bool) -> (f64, [f64; 4]) {
        let mut p = Piano::keyboard(48000).unwrap();
        let mut work = vec![[0.; 8]; 4800];
        p.damper(1.);
        p.process(&mut work[..257]);
        p.note_on(midi, f64::from(85f32 / 127.));
        p.process(&mut work[..4871 - 257]);
        p.note_off(midi);
        p.process(&mut work[..8192 - 4871]);
        if cut {
            p.cut(midi);
        }
        p.process(&mut work);
        let onset = std::array::from_fn(|i| 4. * work[i][0]);
        let mut sum = 0.;
        for _ in 0..960 {
            p.process(&mut work[..1]);
            let bank = &p.keys[usize::from(midi - 21)].string;
            sum += 0.5 * bank.mass * bank.v.iter().map(|v| v * v).sum::<f64>();
        }
        (sum / 960., onset)
    }
    for midi in [21, 36, 60, 72, 96, 108] {
        let (normal, a) = measure(midi, false);
        let (stopped, b) = measure(midi, true);
        assert_ne!(a[0], b[0], "CC120 must affect frame 8192 for MIDI {midi}");
        let diff = (0..4).find(|&i| a[i] as f32 != b[i] as f32);
        println!(
            "MIDI {midi}: f64 delta {}, first f32 offset {diff:?}",
            b[0] - a[0]
        );
        println!("MIDI {midi}: {:.2} dB", 10. * (stopped / normal).log10());
        assert!(stopped.is_finite() && stopped < normal, "MIDI {midi}");
    }
}

#[cfg(test)]
mod coupled_tests {
    use super::*;

    #[test]
    fn partial_spreads_are_local_and_independent() {
        let reference = Piano::keyboard(48000).unwrap();
        let plain = Piano::voiced_keyboard(48000, 0., 1.).unwrap();
        for selected in 0..PAIRED {
            let mut pair = [0.; PAIRED];
            pair[selected] = 2.;
            let model = Piano::partial_keyboard(48000, 2., 1., &[(60, pair)]).unwrap();
            for (i, key) in model.keys.iter().enumerate() {
                let standard = &reference.keys[i];
                if key.midi != 60 {
                    assert_eq!(key.string.w2, standard.string.w2);
                    assert_eq!(key.string.split, standard.string.split);
                    assert_eq!(key.correction, standard.correction);
                    continue;
                }
                for j in 0..PAIRED {
                    let expected = if j == selected {
                        standard
                    } else {
                        &plain.keys[i]
                    };
                    assert_eq!(key.string.w2[j], expected.string.w2[j]);
                    assert_eq!(key.string.split[j], expected.string.split[j]);
                }
                assert!(key.correction > plain.keys[i].correction);
                assert!(key.correction < standard.correction);
            }
        }
    }

    #[test]
    fn partial_overrides_require_unique_paired_keys_and_valid_spreads() {
        for key in [0, 21, 30, 109, 255] {
            assert!(Piano::partial_keyboard(48000, 2., 1., &[(key, [2.; 2])]).is_err());
        }
        for pair in [[0., -0.1], [3.1, 0.], [0., f64::NAN], [f64::INFINITY, 2.]] {
            assert!(Piano::partial_keyboard(48000, 2., 1., &[(60, pair)]).is_err());
        }
        assert!(Piano::partial_keyboard(48000, 2., 1., &[(60, [1.; 2]), (60, [0.; 2])]).is_err());
        assert!(Piano::partial_keyboard(48000, 2., 1., &[(31, [0., 3.]), (108, [3., 0.])]).is_ok());
    }

    #[test]
    fn voicing_rejects_unsupported_parameters() {
        for (cents, coupling) in [
            (-0.1, 1.),
            (3.1, 1.),
            (f64::NAN, 0.),
            (2., -0.1),
            (2., 1.01),
            (0., f64::INFINITY),
            (2., f64::NAN),
        ] {
            assert!(Piano::voiced_keyboard(48000, cents, coupling).is_err());
        }
        assert!(Piano::voiced_keyboard(24000, 2., 1.).is_err());
    }

    #[test]
    fn coupling_preserves_tuning_and_lowers_both_contact_terms() {
        let standard = Piano::keyboard(48000).unwrap();
        let half = Piano::voiced_keyboard(48000, 2., 0.5).unwrap();
        let tuned = Piano::voiced_keyboard(48000, 0., 1.).unwrap();
        for ((a, b), c) in standard.keys.iter().zip(&half.keys).zip(&tuned.keys) {
            assert_eq!(a.string.w2, b.string.w2);
            assert_eq!(a.string.split, b.string.split);
            assert_eq!(a.string.bridge, b.string.bridge);
            assert_eq!(a.correction, b.correction);
            assert_eq!(a.contact.map(|x| x * 0.5), b.contact);
            assert_eq!(a.contact, c.contact);
            assert_eq!(c.string.split, [0.; PAIRED]);
        }
    }

    #[test]
    fn uncoupled_keyboard_keeps_the_strike_but_not_the_octave_response() {
        let mut p = Piano::voiced_keyboard(48000, 3., 0.).unwrap();
        let mut frames = vec![[0.; 8]; 4800];
        p.note_on(72, 0.);
        p.note_on(60, 112. / 127.);
        p.process(&mut frames);
        assert!(frames.iter().any(|x| x[0].abs() > 1e-5));
        assert_eq!(p.keys[72 - 21].string.x, [0.; K]);
        assert_eq!(p.keys[72 - 21].string.dv, [0.; PAIRED]);
        assert!(p.keys[60 - 21].string.dv[0].abs() > 0.);
    }

    #[test]
    fn paired_modes_follow_two_independent_half_strings() {
        let mut piano = Piano::keyboard(48000).unwrap();
        assert!(
            piano.keys[..10]
                .iter()
                .all(|k| k.string.split == [0.; PAIRED])
        );
        let dt = piano.dt;
        for midi in [31, 60, 69, 84, 108] {
            let s = &mut piano.keys[midi - 21].string;
            let mut direct = [[Mode::default(); 2]; PAIRED];
            for (j, pair) in direct.iter_mut().enumerate() {
                let lo = (s.w2[j] - s.split[j]).sqrt();
                let hi = (s.w2[j] + s.split[j]).sqrt();
                assert!(hi > lo);
                if j == 0 {
                    assert!((hi - lo) / (2. * PI) < 1.001);
                }
                for (m, w) in pair.iter_mut().zip([lo, hi]) {
                    m.w = w;
                    m.m = 0.5 * s.mass;
                    m.d = s.damping[j];
                }
            }
            for tick in 0..24000 {
                let drive = if tick == 0 || tick == 5801 { 7. } else { 0. };
                let loss = if tick >= 12000 { 50. } else { 0. };
                let xb = 1e-6 * (tick as f64 * 0.03).sin();
                s.update(dt, loss, drive, 1., xb);
                for (j, pair) in direct.iter_mut().enumerate() {
                    let load = s.strike[j] * drive + s.bridge[j] * xb;
                    for (m, sign) in pair.iter_mut().zip([-1., 1.]) {
                        m.step(0.5 * load, dt, loss * s.pad[j]);
                        assert!((s.x[j] + sign * s.dx[j] - m.x).abs() < 1e-12);
                        assert!((s.v[j] + sign * s.dv[j] - m.v).abs() < 1e-8);
                    }
                }
            }
        }
    }

    #[test]
    fn undriven_pair_needs_the_shared_panel() {
        let mut p = Piano::keyboard(48000).unwrap();
        let receiver = 72 - 21;
        let mut frames = vec![[0.; 8]; 14400];
        for connected in [true, false] {
            p.reset();
            if !connected {
                p.keys[receiver].contact.fill(0.);
            }
            p.note_on(72, 0.);
            p.note_on(60, 112. / 127.);
            p.process(&mut frames);
            let s = &p.keys[receiver].string;
            assert_eq!(s.x.iter().any(|x| x.abs() > 1e-12), connected);
            assert_eq!(s.dv.iter().any(|x| x.abs() > 1e-10), connected);
        }
    }

    #[test]
    fn half_difference_survives_restrike_but_not_full_silence() {
        for rate in [44100, 48000, 88200, 96000, 176400, 192000] {
            let mut p = Piano::keyboard(rate).unwrap();
            let mut audio = vec![[0.; 8]; rate as usize / 30];
            p.note_on(60, 0.62);
            p.process(&mut audio);
            let state = |p: &Piano| {
                let s = &p.keys[60 - 21].string;
                (s.dx, s.dv)
            };
            let first = state(&p);
            assert_ne!(first.1, [0.; PAIRED]);
            p.note_off(60);
            p.note_on(60, 0.7);
            assert_eq!(first, state(&p));
            p.silence_resonance();
            assert!(
                p.keys
                    .iter()
                    .all(|k| k.string.dx == [0.; PAIRED] && k.string.dv == [0.; PAIRED])
            );
            p.process(&mut audio);
            assert_ne!(state(&p).0, [0.; PAIRED]);
            p.reset();
            p.process(&mut audio);
            assert!(audio.iter().all(|frame| frame[0] == 0.));
        }
    }
}

#[test]
fn felt_contact_is_optional_and_resets() {
    assert!(Piano::felt_keyboard(48000, f64::NAN).is_err());
    let play = |p: &mut Piano| {
        let mut block = vec![[0.; 8]; 2048];
        p.note_on(72, 0.86);
        p.process(&mut block);
        assert!(block.iter().flatten().all(|v| v.is_finite()));
        block
    };
    let original = play(&mut Piano::keyboard(48000).unwrap());
    assert!(original == play(&mut Piano::felt_keyboard(48000, 0.).unwrap()));
    let mut felt = Piano::felt_keyboard(48000, 0.18).unwrap();
    let x = play(&mut felt);
    assert!(
        x.iter()
            .zip(&original)
            .any(|(a, b)| (a[0] - b[0]).abs() > 1e-6)
    );
    felt.reset();
    assert!(x == play(&mut felt));
}
