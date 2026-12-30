//! EXP45–50. Live variant. The reference time stepper remains independent.
use super::{J, K, Key, Piano, Voicing, climate::Climate};
use std::f64::consts::PI;

mod action;
mod afterglow;
mod c5;
mod colour;
mod concert;
mod continuity;
mod continuity_data;
mod decay;
mod flight;
mod frame;
mod grand;
pub mod horizon;
mod material;
mod modes;
mod paths;
mod phase;
mod plate;
mod projection;
mod radiation;
mod reduction;
mod register_voice;
mod resonance;
mod scale;
mod scale_voice;
mod soft;
mod treble;
mod voicing;
use horizon::{Course, Field, Flags};
pub use scale::Scale;
use scale::{ACTION, BASS, BODY, DUPLEX, FIELD, UNISON};
const N: usize = K + 2;
type Row = [f32; N];

// Keep every row of the advancing oscillator state adjacent and aligned.
// Strike-only coordinates and tuning geometry occupy the cold end.
#[derive(Default)]
#[repr(C, align(16))]
struct Bank {
    x: Row,
    delta: Row,
    spring: Row,
    drag: Row,
    pad: Row,
    contact: Row,
    bridge: Row,
    projection: [f32; J],
    previous: f32,
    correction: f32,
    radiation: f32,
    scale: f32,
    board_gain: f32,
    board_position: f32,
    auxiliary_damping: f32,
    differential: f32,
    crown_gain: f32,
    rail_gain: f32,
    case_gain: f32,
    rim_gain: f32,
    second: f32,
    lobe: f32,
    transverse: [f32; 2],
    transverse_g: f32,
    transverse_d: f32,
    junction: f32,
    rail_weight: f32,
    segment: f32,
    segment_goal: f32,
    footprint: [f32; 5],
    compression: f64,
    // Work over compression and unloading, in joules. No per-note random state.
    track_work: bool,
    felt_work: f64,
    felt_last: Option<u64>,
    last_force: f64,
    // Reduced transverse modes for partials 4..6 (one partner per mode).
    partner_x: [f32; 3],
    partner_v: [f32; 3],
    partner_g: [f32; 3],
    partner_d: [f32; 3],
    resistance: [f32; 3],
    fourth: [f32; 2],
    fourth_g: f32,
    fourth_d: f32,
    fourth_link: f32,
    slope: f32,
    aperture: f32,
    key_fall: Option<(u64, f64)>,
    winding: f32,
    wound_gain: f32,
    trim_winding: bool,
    winding_depth: f32,
    pickup: radiation::Pickup,
    bloom: voicing::Bloom,
    speed_loss: f32,
    overlap: f32,
    impulse: f32,
    side: scale::Satellites,
    course: Course,
    bottom: u32,
    impact: f32,
    release: f64,
    mechanism: bool,
    fast: bool,
    sync: bool,
    optimized: bool,
    felt_seconds: f64,
    unloading: f64,
    exchange: f32,
    landing: f32,
    last_gap: f64,
    shank: [f64; 2],
    contact_time: f64,
    rebound: f64,
    hit: treble::Contact,
    last_hit: Option<u64>,
    released: Option<u64>,
    frequency: [f64; K],
    base_loss: [f64; K],
}

// Four fixed accumulators preserve the same reduction order in both builds.
#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
#[inline(always)]
fn dot(a: &Row, b: &Row) -> f32 {
    use core::arch::wasm32::*;
    let mut sums = f32x4_splat(0.);
    for j in [0, 4, 8, 12] {
        let load = |r: &Row| f32x4(r[j], r[j + 1], r[j + 2], r[j + 3]);
        sums = f32x4_add(sums, f32x4_mul(load(a), load(b)));
    }
    (f32x4_extract_lane::<0>(sums) + f32x4_extract_lane::<1>(sums))
        + (f32x4_extract_lane::<2>(sums) + f32x4_extract_lane::<3>(sums))
}
#[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
#[inline(always)]
fn dot(a: &Row, b: &Row) -> f32 {
    let mut sums = [0.; 4];
    for i in 0..N {
        sums[i % 4] += a[i] * b[i];
    }
    (sums[0] + sums[1]) + (sums[2] + sums[3])
}

#[inline(always)]
fn project(projection: &[f32; J], panel: &[f32; J]) -> f32 {
    let mut xb = 0.;
    for i in 0..J {
        xb += projection[i] * panel[i];
    }
    xb
}

impl Bank {
    fn configure(&mut self, key: &Key, dt: f64) {
        self.sync = true;
        self.second = 0.35;
        if self.felt_seconds == 0. {
            self.felt_seconds = 0.00017;
            self.unloading = 0.84;
        }
        self.base_loss = key.string.damping;
        let b = &key.string;
        self.frequency = b.w2.map(f64::sqrt);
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
        self.hit.configure(key, dt);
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

    // Both string representations use this same nonlinear hammer and shank.
    #[inline(always)]
    fn impact_force(
        &mut self,
        gap: f64,
        stiffness: f64,
        active: bool,
        h: f64,
        soft: f64,
        weight: f64,
        mass: f64,
        speed: &mut f64,
        pos: &mut f64,
    ) -> f64 {
        let force = if active && gap > 0. {
            if self.last_gap <= 0. {
                self.course.touches += 1;
            }
            let mut stiffness = stiffness * (1. - 0.43 * soft);
            self.contact_time += h;
            if self.mechanism {
                let compression = gap / (gap + 0.00035);
                let hysteresis = if gap < self.last_gap {
                    self.unloading
                } else {
                    1.
                };
                stiffness *= (0.74 + 0.66 * compression) * hysteresis;
            }
            if self.course.flags.group(1) {
                stiffness *= self.course.felt(gap, self.last_gap, h);
            }
            stiffness
                * if self.optimized {
                    grand::compression(gap)
                } else {
                    gap.powf(2.45)
                }
        } else {
            0.
        };
        if gap <= 0. && self.last_gap > 0. {
            self.course.left = true;
            self.course.rebound += *speed as f32 * 0.003;
        }
        if self.track_work && active {
            // Trapezoidal force integral, signed so recoil returns work.
            self.felt_work +=
                0.5 * (self.last_force + force) * (gap.max(0.) - self.last_gap.max(0.));
            self.last_force = force;
        }
        self.last_gap = gap;
        if active {
            if self.mechanism {
                // Flexural and torsional shank velocities, damped towards
                // the hammer. Each pole receives a fraction of the impulse.
                for (v, rate) in self.shank.iter_mut().zip([1450., 3850.]) {
                    *v += h * (0.04 * force / mass - rate * *v);
                    *speed += h * rate * *v;
                }
            }
            *speed -= h * force / mass;
            *pos += h * *speed;
        }
        self.impulse += (h * force * weight) as f32;
        force
    }

    // Use the original internal clock only on the struck string while the
    // hammer can be in contact. The driving panel position is held for one frame.
    #[inline(never)]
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
        // Additional loss only during the first 0.8 ms of a restrike.
        if self.overlap != 0. && (tick.saturating_sub(s.tick) as f64) * h >= 0.0008 {
            self.overlap = 0.;
        }
        let loss = loss + self.overlap;
        if tick <= s.tick {
            self.landing = s.hit as f32;
            self.refresh_winding();
            self.bloom.excite(self.pickup.velocity);
            self.last_gap = 0.;
            self.last_force = 0.;
            self.felt_work = 0.;
            self.course.left = false;
            self.course.touches = 0;
            self.course.memory = 0.;
            self.course.relaxation = h / (self.felt_seconds + h);
            self.course.envelope = (s.hit as f32 * 0.25).powi(2);
            self.contact_time = 0.;
            self.shank = [0.; 2];
            k.speed = s.hit;
        }
        if self.hit.batch {
            return self.batch_step(k, tick, sub, dt, soft, bridge, loss);
        }
        let m = &mut k.string;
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
        let f = self.course.flags;
        let weight = (1. - 0.23 * soft) * if f.on(67) { self.course.angle } else { 1. };
        // The hammer must begin outside the moving string at a restrike.
        // Bound the remaining approach to 1 ms even at velocity one.
        if tick <= s.tick {
            k.pos = weight * m.strike.iter().zip(m.x).map(|(a, x)| a * x).sum::<f64>()
                - (s.hit * 0.001).min(0.00035);
        }
        // The bridge and damper stay fixed over this output frame. During
        // separation, reuse the modal input but still resolve every gap,
        // restoring force, shank update and possible second contact.
        m.prepare_loss(h, loss.into());
        let mut free = None;
        for t in tick..tick + u64::from(sub) {
            let mut gap = k.pos;
            for i in 0..K {
                gap -= weight * m.strike[i] * m.x[i];
            }
            let force = self.impact_force(
                gap,
                s.stiffness,
                t >= s.tick,
                h,
                soft,
                weight,
                k.hammer_mass,
                &mut k.speed,
                &mut k.pos,
            );
            if force == 0. {
                let drive =
                    free.get_or_insert_with(|| m.bridge.map(|b| (b * f64::from(bridge)) / m.mass));
                m.integrate(h, |_, i| drive[i]);
            } else {
                m.integrate(h, |m, i| {
                    (m.strike[i] * force * weight + m.bridge[i] * f64::from(bridge)) / m.mass
                });
            }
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
        let elapsed = (tick + u64::from(sub) - s.tick) as f64 * h;
        // Retire only a retreating hammer, behind a conservative estimate
        // of the next excursion. Free string and bridge motion continues.
        let clear =
            if self.fast && k.midi <= 60 && self.course.left && k.speed < 0. && k.pos < -0.00045 {
                let mut bound = 0.;
                for i in 0..K {
                    if m.w2[i] > 0. {
                        bound +=
                            m.strike[i].abs() * (m.x[i].abs() + m.v[i].abs() / self.frequency[i]);
                    }
                }
                -k.pos > 1.5 * bound + 0.00035
            } else {
                false
            };
        if elapsed >= 0.012 || clear {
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
    // Keep oscillator state in the inner loop. Wear is constant between
    // controller changes and the impulse path never feeds the bridge.
    #[inline(never)]
    fn tile<const FREE: bool>(
        &mut self,
        chunk: &mut [Radiation],
        input: &[(f32, f32)],
        wear: f32,
        dt: f32,
    ) {
        if !self.active && (FREE || input.iter().all(|t| t.0 == 0.)) {
            return;
        }
        let loss = self.loss.map(|x| x * (1. + 1.75 * wear));
        let mut x = self.pos;
        let mut v = self.speed;
        let mut active = self.active;
        for (y, t) in chunk.iter_mut().zip(input) {
            let (impulse, pad) = if FREE { (0., 0.) } else { *t };
            if !active && impulse == 0. {
                continue;
            }
            let damp = dt * pad;
            for i in 0..N {
                let drag = loss[i] + damp;
                let a = if FREE {
                    -(self.spring[i] * x[i])
                } else {
                    self.gain[i] * impulse - self.spring[i] * x[i]
                };
                v[i] += a - drag * (v[i] + 0.5 * a);
                x[i] += v[i];
            }
            let mut sum = 0.;
            for value in v {
                sum += value;
            }
            y[0] += sum;
            active = v[0].abs() + x[0].abs() > 1e-10 || Self::awake(&x, &v);
        }
        self.active = active;
        self.pos = x;
        self.speed = v;
    }
    #[cold]
    fn awake(x: &Row, v: &Row) -> bool {
        let mut activity = 0.;
        for i in 0..N {
            activity += v[i].abs() + x[i].abs();
        }
        activity > 1e-10
    }
    fn clear(&mut self) {
        self.pos.fill(0.);
        self.speed.fill(0.);
        self.active = false;
    }
}

// Keep strike-only geometry and band limits away from the per-frame bank.
struct StrikeTable {
    pickup: [f32; 2],
    geometry: Scale,
    band: [f64; K],
    last_shape: Option<(u8, f64, f32)>,
}
// Both wound banks read each key's short run contiguously.
const TILE: usize = 32;
type Wound = [[(f32, f32); TILE]; 33];
#[derive(Clone, Copy)]
struct Tail {
    #[cfg(feature = "path-probe")]
    stage: [Radiation; 6],
    drive: [f32; 3],
    edge: f32,
}
impl Default for Tail {
    fn default() -> Self {
        Self {
            #[cfg(feature = "path-probe")]
            stage: [[0.; 3]; 6],
            drive: [0.; 3],
            edge: 0.,
        }
    }
}
pub struct Live {
    study_release: bool,
    study_touch: bool,
    study_balance: bool,
    study_stage: bool,
    pair: bool,
    coupled: bool,
    string_pair: bool,
    timber: bool,
    modal_loss: bool,
    field_pickup: bool,
    history: u8,
    board: [Knock; 10],
    #[cfg(feature = "path-probe")]
    /// Incremental three-point radiation at the last processed sample.
    pub last_paths: [Radiation; 11],
    study_mask: u32,
    concert: concert::Voicing,
    radiation: u8,
    voicing: u8,
    afterglow: u8,
    experiment: u8,
    crown: treble::Crown,
    wood: concert::Wood,
    paths_mask: u8,
    support: frame::Support,
    phase: bool,
    material: bool,
    scale_voice: bool,
    register_voice: u8,
    exact_pitch: bool,
    refined: bool,
    even_readout: bool,
    colour: bool,
    c5: c5::Trial,
    #[cfg(feature = "decay-probe")]
    trial_material: material::Trial,
    #[cfg(feature = "decay-probe")]
    phase_trial: Option<(u8, [f64; 4])>,
    #[cfg(feature = "path-probe")]
    pub trace_key: u8,
    #[cfg(feature = "path-probe")]
    pub trace: [f32; 6],
    soft_tone: bool,
    decay_mask: u8,
    #[cfg(feature = "decay-probe")]
    probe: [f64; 3],
    batching: bool,
    balance: bool,
    design: reduction::Design,
    projection: projection::Projection,
    rim: afterglow::Rim,
    burst: Option<(u64, u8)>,
    strikes: Box<[StrikeTable]>,
    felt_weight: [f64; K],
    piano: Piano,
    banks: Box<[Bank]>,
    flight: Box<[flight::Group]>,
    packed: bool,
    upper: Box<[Upper]>,
    extra: Box<[Upper]>,
    body: scale::Body,
    field: Field,
    trials: resonance::Trials,
    chassis: resonance::Chassis,
    panel_scale: f64,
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
    /// Configure a fresh player before prepare_profile. Existing clients remain unchanged.
    pub fn stage_response(&mut self) {
        self.study_response(true, true, true);
        self.study_stage = true;
    }

    /// EXP-PNO-1770/1771. Enable split fundamentals with optional bridge
    /// and damper coupling before prepare_profile(1761).
    pub fn resonant_response(&mut self, coupled: bool) {
        self.stage_response();
        self.pair = true;
        self.coupled = coupled;
    }

    /// EXP-PNO-1777/1778. Requires the Stage and Pair setup.
    pub fn string_response(&mut self, timber: bool) {
        self.resonant_response(false);
        self.string_pair = true;
        self.timber = timber;
    }

    /// EXP-PNO-1783/85/86. Configure before prepare_profile.
    pub fn bridge_response(&mut self, field: bool) {
        self.string_response(true);
        self.modal_loss = true;
        self.field_pickup = field;
    }

    /// Research ablations. Bits: contact work, fourth mode, projection, damper, unequal partners.
    /// Select once on a fresh engine before preparing the profile.
    pub fn history_response(&mut self, mask: u8) {
        self.bridge_response(true);
        self.history = mask & 31;
    }

    /// Select Study voicing before preparing a profile.
    pub fn study_response(&mut self, release: bool, touch: bool, balance: bool) {
        self.study_stage = false;
        self.pair = false;
        self.coupled = false;
        self.string_pair = false;
        self.timber = false;
        self.modal_loss = false;
        self.field_pickup = false;
        self.history = 0;
        self.study_balance = balance;
        self.study_release = release;
        self.study_touch = touch;
    }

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
            #[cfg(feature = "path-probe")]
            last_paths: [[0.; 3]; 11],
            study_release: false,
            study_touch: false,
            study_balance: false,
            study_stage: false,
            pair: false,
            coupled: false,
            string_pair: false,
            timber: false,
            modal_loss: false,
            field_pickup: false,
            history: 0,
            board: [
                (103., 0.32),
                (142., 0.26),
                (197., 0.36),
                (242., 0.21),
                (299., 0.29),
                (354., 0.18),
                (488., 0.21),
                (576., 0.22),
                (721., 0.17),
                (932., 0.13),
            ]
            .map(|(f, t)| Knock::new(dt, f, t)),
            study_mask: 0,
            concert: Default::default(),
            radiation: 0,
            voicing: 0,
            afterglow: 0,
            experiment: 0,
            crown: treble::Crown::new(dt),
            wood: concert::Wood::new(dt),
            paths_mask: 0,
            support: frame::Support::default(),
            phase: false,
            material: false,
            scale_voice: false,
            register_voice: 0,
            exact_pitch: false,
            refined: false,
            even_readout: false,
            colour: false,
            c5: c5::Trial::OFF,
            #[cfg(feature = "decay-probe")]
            trial_material: material::Trial::default(),
            #[cfg(feature = "decay-probe")]
            phase_trial: None,
            #[cfg(feature = "path-probe")]
            trace_key: 0,
            #[cfg(feature = "path-probe")]
            trace: [0.; 6],
            soft_tone: false,
            decay_mask: 0,
            #[cfg(feature = "decay-probe")]
            probe: [1.; 3],
            batching: false,
            balance: false,
            design: Default::default(),
            projection: projection::Projection::new(dt),
            rim: afterglow::Rim::new(dt),
            burst: None,
            strikes: piano
                .keys
                .iter()
                .map(|k| StrikeTable {
                    pickup: [0.; 2],
                    geometry: Scale::model(k.midi),
                    band: [0.; K],
                    last_shape: None,
                })
                .collect(),
            felt_weight: std::array::from_fn(|i| {
                let n = (i + 1) as f64;
                (-0.0011 * n * n).exp()
            }),
            piano,
            banks,
            packed: false,
            flight: vec![flight::Group::default(); 88 / 4].into_boxed_slice(),
            upper: (21..54)
                .map(|_| Upper::default())
                .collect::<Vec<_>>()
                .into_boxed_slice(),
            extra: (21..54)
                .map(|_| Upper::default())
                .collect::<Vec<_>>()
                .into_boxed_slice(),
            body: scale::Body::new(dt),
            field: Field::new(dt),
            trials: Default::default(),
            chassis: Default::default(),
            panel_scale: 1.,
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
            b.pickup.clear(&mut b.scale);
            b.winding = 0.;
            b.last_hit = None;
            b.released = None;
            b.speed_loss = 0.;
            b.overlap = 0.;
        }
        for u in &mut self.extra {
            u.clear();
        }
        self.body.clear();
        let (t, h, d, a) = self.environment;
        self.set_environment(t, h, d, a).is_ok()
    }
    /// Experiments are numbered 53..102, least significant bit first.
    /// The extra coordinates are allocated at initialization and reset on a preset change.
    pub fn horizon(&mut self, bits: u64, count: usize, fast: bool) -> bool {
        if bits > horizon::ALL || count > 36 {
            return false;
        }
        self.field.clear();
        self.field.flags = Flags(bits);
        self.field.count = count;
        self.field.fast = fast;
        for b in &mut self.banks {
            b.course.clear();
            b.fast = fast;
        }
        let (t, h, d, a) = self.environment;
        self.set_environment(t, h, d, a).is_ok()
    }
    /// EXP121–140. Bit zero selects 121. Zero restores EXP113.
    pub fn resonance(&mut self, mask: u32) -> bool {
        if mask > resonance::ALL {
            return false;
        }
        if self.trials.0 == mask {
            return true;
        }
        self.trials = resonance::Trials(mask);
        self.chassis.clear();
        let (t, h, d, a) = self.environment;
        self.set_environment(t, h, d, a).is_ok()
    }
    pub fn hall(&mut self, lid: f32, width: f32, people: f32, floor: f32) -> bool {
        self.packed = false;
        if !(2.0..=80.).contains(&width)
            || ![lid, people, floor].iter().all(|x| (0.0..=1.).contains(x))
        {
            return false;
        }
        self.field.lid = lid;
        self.field.width = width;
        self.field.audience = people;
        self.field.floor = floor;
        let (t, h, d, _) = self.environment;
        self.field.tune(t, h, d);
        self.chassis
            .tune(self.trials, self.dt, lid, floor, self.panel_scale);
        true
    }
    pub fn set_environment(
        &mut self,
        temp: f64,
        rh: f64,
        hours: f64,
        pitch: u16,
    ) -> Result<(), &'static str> {
        self.packed = false;
        if self.batching {
            // Only fixed, validated preset setters call this during setup.
            return Ok(());
        }
        if !matches!(pitch, 440 | 442) {
            return Err("expected 440 or 442 Hz");
        }
        // Presets always start at the same 20 C, 50% RH equilibrium.
        let mut exposure = Climate::default();
        exposure.advance(temp, rh, hours)?;
        self.environment = (temp, rh, hours, pitch);
        self.chassis.loss = (self.projection.mask & 3) | ((self.paths_mask & 32) >> 3);
        self.field.extended = self.design.mask & 16 != 0
            && self.field.flags.0 == horizon::ALL
            && self.field.count == 36;
        self.field.tune(temp, rh, hours);
        self.support.tune(self.dt, self.coupling);
        let mut climate = exposure.scales();
        self.panel_scale = climate.panel_frequency;
        self.chassis.tune(
            self.trials,
            self.dt,
            self.field.lid,
            self.field.floor,
            self.panel_scale,
        );
        self.projection
            .tune(self.dt, self.panel_scale * f64::from(pitch) / 440.);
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
            let table = &mut self.strikes[usize::from(k.midi - 21)];
            if k.midi == 86 {
                table.geometry = Scale::model(k.midi);
                if self.material {
                    table.geometry.location *= 1.07;
                }
            }
            #[cfg(feature = "decay-probe")]
            if self.trial_material.0 == k.midi {
                table.geometry = Scale::model(k.midi);
                self.trial_material
                    .adjust(&mut table.geometry, &mut settings);
            }
            let scale = table.geometry;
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
            if self.trials.0 & 1023 != 0 {
                self.trials.voice(&mut settings, scale);
            }
            treble::voice(&mut settings, self.experiment);
            let profile = grand::Profile(self.study_mask);
            profile.tune(&mut settings, scale, b);
            self.concert.tune(&mut settings, scale);
            b.course
                .tune(&mut settings, scale, self.field.flags, self.dt);
            b.course.wire(profile, k.midi);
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
            radiation::decay(self.radiation, &mut settings);
            voicing::damp(self.voicing, &mut settings);
            afterglow::tune(self.afterglow, &mut settings);
            b.optimized = profile.on(200);
            self.design.bridge(&mut settings, scale, self.coupling);
            self.design.decay(&mut settings);
            paths::tune(self.paths_mask, &mut settings);
            #[cfg(feature = "decay-probe")]
            decay::tune(&mut settings, self.probe);
            if self.decay_mask & 1 != 0 {
                decay::unison(&mut settings);
            }
            self.support.transfer(&mut settings);
            let factors = if self.material && k.midi == 86 {
                Some([1.62, 0.9, 1.95, 1.])
            } else {
                phase::scale(self.phase, k.midi)
            };
            #[cfg(feature = "decay-probe")]
            let factors = self
                .phase_trial
                .filter(|(note, _)| *note == k.midi)
                .map(|(_, values)| values)
                .or(factors);
            if let Some(v) = factors {
                phase::tune(&mut settings, v);
            }
            if self.scale_voice && k.midi < 77 {
                scale_voice::damp(&mut settings);
            }
            let course_trial = self.c5 != c5::Trial::OFF
                && self.study & UNISON != 0
                && (71..=73).contains(&k.midi);
            if course_trial {
                self.c5.tune(&mut settings);
            }
            if self.register_voice != 0 {
                register_voice::tune(self.register_voice, &mut settings, self.study & UNISON != 0);
            }
            if self.exact_pitch {
                register_voice::align(&mut settings, pitch);
                b.course.detune = 0.;
            }
            // EXP-PNO-1764. Both parts of the split second mode share the
            // same loss. Set it before configuring the scalar and SIMD banks.
            let band = if self.study_stage {
                ease((midi - 36.) / 12.) * (1. - ease((midi - 68.) / 11.))
            } else {
                0.
            };
            b.auxiliary_damping = 0.375 + 0.105 * band as f32;
            settings.string.damping[1] *= 1. - 0.62 * band;
            b.board_position = ((midi - 57.) / 19.).clamp(-1., 1.) as f32;
            b.board_gain = (settings.radiation_gain / settings.string.mass * band) as f32;
            let region = ease((midi - 44.) / 11.) * (1. - ease((midi - 77.) / 8.));
            let weight = region * (0.64 + 0.36 * ease((midi - 59.) / 10.));
            if self.pair && weight > 0. {
                let s = &mut settings.string;
                let f = s.w2[0].sqrt() / (2. * PI);
                // The two squared frequencies are target * exp(+/-u).
                // Preserve geometric centre; cap total width near 1.9 cents.
                let width = if self.coupled { 0.445 } else { 0.36 };
                let u = (width * weight / f).min(0.0011);
                s.split[0] = s.w2[0] * u.sinh();
                s.w2[0] *= u.cosh();
            }
            // Symmetric slip keeps the mean velocity and contracts the
            // difference by exp(-2*gamma*dt) each free sample.
            b.differential = if self.coupled {
                (-0.5 * (-2. * self.dt * 0.85 * region).exp_m1()) as f32
            } else {
                0.
            };
            // EXP-PNO-1777. H2 already has two branches. H3 borrows a
            // second, weakly radiating coordinate via a viscous junction.
            b.junction = 0.;
            b.transverse_g = 0.;
            b.transverse_d = 0.;
            b.rail_weight = 0.;
            b.track_work = self.history & 1 != 0;
            b.resistance = [0.; 3];
            b.partner_g = [0.; 3];
            b.partner_d = [0.; 3];
            b.fourth_link = 0.;
            b.slope = 0.;
            b.aperture = 1.;
            b.segment = 0.;
            b.segment_goal = 0.;
            b.footprint = [0.45, 0.55, 0.62, 0.67, 0.70];
            if self.string_pair && band > 0. {
                let h = &mut settings.string;
                let plain = band * ease((midi - 44.) / 13.);
                // Only add loss as the octave enters the upper midrange.
                // Lower notes already have deep H2 cancellation.
                if self.history & 2 != 0 && h.w2[3] > 0. {
                    // A weak transverse branch of equal effective mass.
                    // Its frequency offset grows in proportion to stiffness.
                    // Restrict lower internal losses to the same transition
                    // used by the transverse branch, never to a single key.
                    h.damping[3] *= 1. - 0.37 * plain;
                    h.damping[4] *= 1. - 0.30 * plain;
                    h.damping[5] *= 1. - 0.30 * plain;
                    if self.history & 16 != 0 {
                        // Integrate the differential resistance analytically. The
                        // mass-weighted sum is unchanged by this substep alone.
                        let mass = 2.0_f64;
                        let link = -mass / (1. + mass)
                            * (-(1. + 1. / mass) * self.dt * 7.0 * plain).exp_m1();
                        for j in 0..3 {
                            let u = h.w2[j + 3].sqrt();
                            if u > 0. && u * self.dt < 2.8 {
                                h.damping[j + 3] *= 1. + (1.1 - 1.) * plain;
                                b.resistance[j] = link as f32;
                                b.partner_g[j] = (4.
                                    * (0.5 * u * (1. + 0.00009) * self.dt).sin().powi(2))
                                    as f32;
                                let local = ease((u / (2. * PI) - 2150.) / 920.);
                                b.partner_d[j] = (2. * self.dt * (0.42 + 0.66 * local)) as f32;
                            }
                        }
                    } else {
                        let w = h.w2[3].sqrt();
                        let stretch = (w - 4. * h.w2[0].sqrt()).max(0.);
                        let dw = (0.016 * stretch + 0.000065 * w).min(4.);
                        b.fourth_g = (4. * (0.5 * (w + dw) * self.dt).sin().powi(2)) as f32;
                        b.fourth_d = (2. * self.dt * 0.72) as f32;
                        b.fourth_link = (-0.5 * (-2. * self.dt * 0.42 * plain).exp_m1()) as f32;
                    }
                }
                if self.history & 4 != 0 {
                    // Finite radiator: small support gradient sees the difference mode.
                    b.slope = (0.04 * plain * (0.64 + 0.36 * f64::from(b.board_position))) as f32;
                    // The H3 radiator is broad. Keep the other modes
                    // localized rather than averaging all four with one aperture.
                    let x = h.w2[2].sqrt() * 0.062 / 343.;
                    if x > 0. {
                        b.aperture = (1. + 0.60 * plain * (x.sin() / x - 1.)) as f32;
                    }
                }
                let octave_hz = h.w2[1].sqrt() / (2. * PI);
                h.damping[1] += 0.27 * plain * ease((octave_hz - 520.) / 300.);
                // As the wavelength approaches the rib spacing, the
                // receiving area shrinks. Proxy for a lossy local load,
                // not measured mobility. Never use negative resistance.
                let local = if self.modal_loss {
                    let f = h.w2[0].sqrt() / (2. * PI);
                    h.damping[0] += 0.22 * plain * ease((f - 250.) / 240.);
                    ease((h.w2[2].sqrt() / (2. * PI) - 1100.) / 540.)
                } else {
                    0.
                };
                h.damping[2] *= 1. - 0.39 * plain * (1. - 0.52 * local);
                let omega = h.w2[2].sqrt() + 2. * PI * 0.19;
                b.transverse_g = (4. * (0.5 * omega * self.dt).sin().powi(2)) as f32;
                b.transverse_d = (2. * self.dt * (0.31 + 0.25 * local)) as f32;
                b.junction = (-0.5 * (-2. * self.dt * 2.15 * plain).exp_m1()) as f32;
                if self.timber {
                    b.rail_weight = (0.79 * band) as f32;
                }
            }
            b.configure(&settings, self.dt);
            b.overlap = 0.;
            b.second = self.concert.participation(k.midi);
            b.crown_gain =
                (settings.radiation_gain / settings.string.mass * ease((midi - 76.) / 29.)) as f32;
            b.rim_gain = b.crown_gain
                * (0.7 + 0.5 * ease((midi - 88.) / 10.) + 2.3 * ease((midi - 99.) / 9.)) as f32;
            table.last_shape = None;
            table.band = b
                .frequency
                .map(|w| 1. - ease((w / (2. * PI) - 15000.) / 3000.));
            #[cfg(feature = "decay-probe")]
            if matches!(
                self.register_voice,
                register_voice::LIGHT | register_voice::STRONG
            ) {
                register_voice::contact(self.register_voice, k.midi, &mut table.band);
            }
            b.mechanism = self.study & ACTION != 0;
            if self.study != 0 {
                let mut side = std::mem::take(&mut b.side);
                side.tune(&settings, b, self.dt, self.study);
                if self.trials.on(129) {
                    side.offset_hit(resonance::middle(midi) as f32);
                }
                side.segments(profile, &settings, self.dt);
                b.side = side;
            }
            if self.exact_pitch {
                register_voice::stabilize(
                    b,
                    if self.coupled {
                        0.29 * weight as f32
                    } else {
                        0.
                    },
                );
                if self.pair && weight > 0. {
                    b.side.g[1] = (b.spring[0] + b.spring[K]) * 0.5;
                    b.course.g[2] = b.side.g[1];
                }
            }
            b.pickup.study = 0.;
            b.pickup.colour = 0.;
            b.bloom.study = 0.;
            b.bloom.lower = 0.;
            radiation::observe(
                self.radiation,
                b,
                k.midi,
                self.voicing,
                self.dt,
                self.afterglow,
            );
            self.projection.configure(b, midi, self.dt);
            b.winding_depth = 0.;
            self.design.voice(b, k.midi, scale);
            if self.balance {
                reduction::balance(b, k.midi);
            }
            if self.paths_mask != 0 {
                paths::project(self.paths_mask, b, midi, self.dt);
                #[cfg(feature = "decay-probe")]
                decay::project(b, k.midi, self.probe);
            }
            if self.scale_voice {
                scale_voice::configure(b, k.midi);
            }
            if course_trial {
                self.c5.observe(b);
            }
            if self.register_voice != 0 {
                register_voice::observe(self.register_voice, b, k.midi);
                if self.refined {
                    action::voice(b, k.midi, 0.5, 0.5);
                    if self.even_readout {
                        action::even_readout(b, k.midi);
                        if self.colour {
                            colour::attack(b, k.midi);
                        }
                    }
                }
            }
            if self.study_touch {
                let note = f64::from(k.midi);
                let span = (ease((note - 31.) / 14.) * (1. - ease((note - 72.) / 11.))) as f32;
                let lower = span * (1. - ease((note - 60.) / 7.) as f32);
                // Restore some first-mode radiation without amplifying its octave.
                let body = 1. + 0.56 * lower;
                b.radiation *= body;
                b.second *= (1. - 0.26 * lower) / body;
                if self.study_balance {
                    // A gradual transition across the wound/plain break, not single-key EQ.
                    let wound = (ease((note - 44.) / 4.) * (1. - ease((note - 52.) / 6.))) as f32;
                    let steel = (ease((note - 56.) / 4.) * (1. - ease((note - 61.) / 4.))) as f32;
                    let upper = (ease((note - 63.) / 4.) * (1. - ease((note - 69.) / 5.))) as f32;
                    let waist = (ease((note - 55.) / 5.) * (1. - ease((note - 64.) / 4.))) as f32;
                    let gain = 1. + 0.30 * wound + 0.24 * steel;
                    b.radiation *= gain;
                    b.second *= (1. - 0.36 * wound - 0.25 * steel) / gain;
                    let trim = 1. + 0.13 * waist - 0.15 * upper;
                    b.bloom.rest *= trim;
                    b.bloom.body *= trim;
                    b.bloom.prompt *= trim;
                    b.bloom.clear();
                    b.pickup.colour = 1.2 * upper + 0.55 * wound;
                    b.bloom.lower = lower;
                }
                b.pickup.study = span;
                b.bloom.study = span;
                b.bloom.reference = b.bloom.rest;
            }
            table.pickup = [b.second, b.lobe];
            if course_trial {
                self.c5.strike(b, table.pickup[1]);
            }
            if self.decay_mask & 2 != 0 {
                decay::readout(b, k.midi, table.pickup);
            }
            if self.afterglow & 64 != 0 && self.study != 0 {
                afterglow::unison(b, k.midi, b.pickup.velocity, self.dt);
                paths::soft(self.paths_mask, b, k.midi);
                if self.decay_mask & 1 != 0 {
                    decay::third(b, k.midi);
                }
            }
            k.hammer_mass = settings.hammer_mass;
            k.string = settings.string;
            Self::age(k, b, self.wear, self.dt);
            if self.soft_tone && self.afterglow & 64 != 0 && self.study != 0 {
                soft::voice(k, b, self.dt, self.wear, self.decay_mask, self.material);
                if self.scale_voice && self.decay_mask == 3 {
                    scale_voice::treble(k, b, self.register_voice == register_voice::EVEN);
                    if self.colour {
                        colour::partial(k, b, self.dt, self.wear);
                    }
                }
            }
            if self.afterglow & 1 != 0 {
                afterglow::second(k, b, self.wear, self.dt);
            }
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
        bank.hit.loss = None;
    }
    /// Felt hardness -1..1, string wear 0..1, mechanism level 0..1.
    pub fn action(&mut self, hardness: f32, wear: f32, level: f32) -> bool {
        self.packed = false;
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
                if self.afterglow & 1 != 0 {
                    afterglow::second(k, b, wear, self.dt);
                }
            }
        }
        true
    }
    /// A second score event during the same hammer flight cannot create
    /// another hammer. Keep the stronger command at its original time.
    /// Live fingers and retriggers after arrival still use note_on directly.
    pub fn score_on(&mut self, key: u8, velocity: u8) -> bool {
        if !(1..=127).contains(&velocity) {
            return false;
        }
        if self.pending(key) {
            let i = usize::from(key - 21);
            let b = &mut self.banks[i];
            b.released = None;
            if velocity <= b.pickup.velocity {
                self.packed = false;
                self.piano.keys[i].held = true;
                b.release = 1.;
                return true;
            }
            // The replaced launch never reached the string.
            b.last_hit = None;
        }
        self.note_on(key, velocity)
    }
    pub fn note_on(&mut self, key: u8, velocity: u8) -> bool {
        self.packed = false;
        if velocity > 127 || !self.piano.note_on(key, f64::from(velocity) / 127.) {
            return false;
        }
        let i = usize::from(key - 21);
        self.banks[i].overlap = 0.;
        if velocity != 0 && self.piano.keys[i].stroke.is_some() {
            let b = &mut self.banks[i];
            self.projection.strike(key);
            let changed = b.pickup.velocity != velocity;
            b.pickup.strike(velocity, self.dt, &mut b.scale);
            if b.rail_weight != 0. {
                b.segment_goal = b.rail_weight
                    * b.radiation
                    * if self.field_pickup {
                        // Concentrate higher modes in hard strikes.
                        0.055 + 1.12 * ease((f64::from(velocity) - 54.) / 62.) as f32
                    } else {
                        0.12 + 0.88 * ease((f64::from(velocity) - 28.) / 84.) as f32
                    };
                if b.pickup.left == 0 {
                    b.segment = b.segment_goal;
                }
            }
            if changed && self.study & UNISON != 0 && (71..=73).contains(&key) {
                self.c5.strike(b, self.strikes[i].pickup[1]);
            }
            if changed && self.decay_mask & 2 != 0 {
                decay::readout(b, key, self.strikes[i].pickup);
            }
            if changed && self.afterglow & 1 != 0 {
                afterglow::second(&mut self.piano.keys[i], b, self.wear, self.dt);
            }
            if changed && self.afterglow & 64 != 0 && self.study != 0 {
                afterglow::unison(b, key, velocity, self.dt);
                paths::soft(self.paths_mask, b, key);
                if self.decay_mask & 1 != 0 {
                    decay::third(b, key);
                }
            }
            if changed && self.soft_tone && self.afterglow & 64 != 0 && self.study != 0 {
                soft::voice(
                    &mut self.piano.keys[i],
                    b,
                    self.dt,
                    self.wear,
                    self.decay_mask,
                    self.material,
                );
                if self.scale_voice && self.decay_mask == 3 {
                    scale_voice::treble(
                        &mut self.piano.keys[i],
                        b,
                        self.register_voice == register_voice::EVEN,
                    );
                    if self.colour {
                        colour::partial(&mut self.piano.keys[i], b, self.dt, self.wear);
                    }
                }
            }
        }
        if let Some(s) = self.piano.keys[i].stroke.as_mut() {
            s.stiffness *= self.felt;
            let b = &mut self.banks[i];
            if velocity != 0 {
                let f = self.field.flags;
                let now = self.piano.tick;
                let age = |then: u64| (now.saturating_sub(then)) as f64 * self.piano.dt;
                let v = f64::from(velocity) / 127.;
                if f.on(68) {
                    // Key lever kinetic energy and increasing action losses.
                    s.hit *= ((1. - 0.085 * v * v) / (1. + 0.09 * (1. - v))).sqrt();
                }
                if f.on(69) {
                    if let Some(t) = b.released {
                        let elapsed = age(t);
                        // Once lift reaches 0.64 the multiplier is exactly one.
                        if elapsed < 0.007 {
                            let lift = 1. - (-elapsed / 0.006).exp();
                            s.hit *= 0.72 + 0.28 * (lift / 0.64).min(1.);
                        }
                    }
                }
                if f.on(70) {
                    if let Some(t) = b.last_hit {
                        s.stiffness *= 1. - 0.14 * (-age(t) / 0.13).exp();
                    }
                }
                if f.on(71) {
                    s.stiffness *= 0.92 + 0.25 * f64::from(self.wear);
                }
                if f.on(72) {
                    s.stiffness *= self.field.warmth;
                }
                if f.on(97) {
                    s.stiffness *= 1. - 0.22 * self.piano.soft;
                }
                if f.on(99) {
                    if let Some((other, t)) = self.field.last_note {
                        if (1..=2).contains(&other.abs_diff(key)) && now > t && age(t) < 0.043 {
                            self.field.gliss += 0.021 * v as f32 * self.mechanical;
                        }
                    }
                    self.field.last_note = Some((key, now));
                }
                // The moving contact already samples the string during compression.
                // Do not predict its velocity from the treble state at key-down.
                if self.history & 1 == 0 && f.on(100) && !(self.refined && key >= 77) {
                    s.hit *= 1. + 0.06 * (f64::from(b.delta[0]) / self.dt).clamp(-1., 1.);
                }
                if f.on(101) {
                    s.stiffness *= 0.76 + 0.57 * v * v * (3. - 2. * v);
                }
                let (mut point, mut width, mut stiffness) = self.trials.strike(key, v);
                grand::Profile(self.study_mask).strike(
                    key,
                    v,
                    self.wear,
                    &mut point,
                    &mut width,
                    &mut stiffness,
                );
                self.concert
                    .crown(key, v, &mut point, &mut width, &mut stiffness);
                self.design.felt(key, v, &mut point, &mut width);
                let m = f64::from(key);
                // EXP-PNO-1765. Smooth modal contact footprint for hard
                // strikes. The force solver uses this same projection in
                // both directions; do not boost the bridge output.
                let loud = if self.study_stage {
                    ease((f64::from(velocity) - 76.) / 42.)
                        * ease((m - 55.) / 10.)
                        * (1. - ease((m - 70.) / 10.))
                } else {
                    0.
                };

                s.hit *= self.concert.touch(v, b.last_hit.map(age));
                s.stiffness *= stiffness;
                if self.experiment & 2 != 0 {
                    let t = ease((f64::from(key) - 76.) / 29.);
                    s.stiffness *= 1. + t * (0.38 * v * v - 0.14);
                }
                let shape = (velocity, self.piano.soft, self.wear);
                if f.on(97) && self.strikes[i].last_shape != Some(shape) {
                    self.strikes[i].last_shape = Some(shape);
                    let shift = 0.005 * self.piano.soft + point;
                    let geometry = self.strikes[i].geometry;
                    if self.field_pickup && b.rail_weight != 0. {
                        // Pairwise projection at the bridge. Approximate a
                        // lateral mode by its first two spatial harmonics.
                        let u = 0.5 + 0.38 * f64::from(b.board_position);
                        for (j, weight) in b.footprint.iter_mut().enumerate() {
                            let n = 5.5 + 2. * j as f64;
                            let node = (PI * n * (geometry.location + shift)).sin();
                            let plate = (PI * u).sin() + 0.32 * (2. * PI * u).sin();
                            *weight = ((0.43 + 0.05 * j as f64)
                                * (0.65 + 0.48 * node.abs() * plate))
                                as f32;
                        }
                    }
                    let m = &mut self.piano.keys[i].string;
                    for j in 0..K {
                        let n = (j + 1) as f64;
                        if m.w2[j] == 0. {
                            continue;
                        }
                        let x = PI * n * geometry.width * width * (1. + 0.4 * f64::from(self.wear))
                            / (2. * geometry.length);
                        let band = self.strikes[i].band[j];
                        m.strike[j] = (PI * n * (geometry.location + shift)).sin() * x.sin() / x
                            * band
                            * (1. - 0.45 * loud * ease((n - 2.) / 3.))
                            * if f.on(71) { self.felt_weight[j] } else { 1. }
                            * if self.afterglow & 8 != 0 {
                                afterglow::felt(key, v, j)
                            } else {
                                1.
                            };
                    }
                    m.strike[1] *= self.support.excitation(key, velocity);
                    #[cfg(feature = "decay-probe")]
                    if self.study & UNISON != 0 && (71..=73).contains(&key) {
                        self.c5.shape(&mut m.strike, &m.w2, v);
                    }
                }
                if self.study & BASS != 0 && key < 49 {
                    b.speed_loss = 0.16 * f32::from(velocity) / 127.;
                }
                if b.mechanism {
                    let dt = self.piano.dt;
                    let tick = self.piano.tick;
                    let age = |t: u64| tick.saturating_sub(t) as f64 * dt;
                    if let Some(t) = b.last_hit {
                        if self.refined && key > 78 {
                            b.overlap = action::overlap(
                                key,
                                age(t),
                                b.frequency[0],
                                self.piano.keys[i].string.pad[0] as f32,
                            );
                        }
                        s.stiffness *= 1. + 0.16 * (-age(t) / 0.085).exp();
                    }
                    if let Some(t) = b.released {
                        s.hit *= 0.65 + 0.35 * ease(age(t) / 0.024);
                    }
                    if self.history & 1 != 0 {
                        // Slow compression is evaluated lazily at the next launch.
                        // 6 mJ and the recovery time are test parameters.
                        let w = b.felt_work.max(0.);
                        let load = w / (0.006 + w);
                        let rem = b.felt_last.map_or(0., |t| {
                            (b.compression + (1. - b.compression) * load) * (-age(t) / 1.85).exp()
                        });
                        b.compression = rem;
                        b.felt_last = Some(tick);
                        b.felt_work = 0.;
                        s.stiffness *= 1. + 0.28 * rem;
                    } else if self.field_pickup {
                        // Slow component of compression, distinct from
                        // contact hysteresis. Saturates for repeated blows.
                        let rem = b
                            .last_hit
                            .map_or(0., |t| b.compression * (-age(t) / 0.58).exp());
                        s.stiffness *= 1. + 0.16 * rem;
                        b.compression = rem + (1. - rem) * 0.46 * v * v;
                    }
                    b.last_hit = Some(tick);
                    b.released = None;
                }
            }
        }
        self.banks[i].hit.batch = false;
        if self.experiment & 1 != 0 && velocity != 0 {
            let k = &self.piano.keys[i];
            self.banks[i].hit.project(k);
            let now = self.piano.tick;
            let (start, count) = self.burst.get_or_insert((now, 0));
            if (now - *start) as f64 * self.piano.dt >= 0.008 {
                *start = now;
                *count = 0;
            }
            *count = count.saturating_add(1);
            self.banks[i].hit.batch = *count >= 12;
            if *count == 12 {
                // Travel takes 12 ms. Every hammer in this group is still pending.
                for (b, k) in self.banks.iter_mut().zip(&self.piano.keys) {
                    if k.stroke.is_some_and(|s| s.tick > now) {
                        b.hit.batch = true;
                    }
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
        self.lift(key, speed, false);
    }
    /// In a recorded performance the nonzero note-on represents a launched
    /// hammer. A short gate can release the damper before impact. A live
    /// finger, in contrast, can still cancel a pending key gesture.
    pub fn score_release(&mut self, key: u8, speed: u8) {
        self.lift(key, speed, true);
    }
    fn lift(&mut self, key: u8, speed: u8, recorded: bool) {
        self.packed = false;
        if (21..=108).contains(&key) && self.piano.keys[usize::from(key - 21)].held {
            if self.study & ACTION != 0 {
                self.banks[usize::from(key - 21)].released = Some(self.piano.tick);
                self.knocks[0].v -= 0.00013 * (f32::from(speed.min(127)) / 127.).powi(2);
            }
            self.banks[usize::from(key - 21)].key_fall =
                Some((self.piano.tick, self.piano.keys[usize::from(key - 21)].env));
            self.banks[usize::from(key - 21)].release = 0.5 + f64::from(speed.min(127)) / 128.;
        }
        if recorded && self.pending(key) {
            self.piano.keys[usize::from(key - 21)].held = false;
        } else {
            self.piano.note_off(key);
        }
    }
    pub fn cut(&mut self, key: u8) {
        self.packed = false;
        self.piano.cut(key);
    }
    pub fn latency(&self) -> usize {
        self.piano.hammer_latency()
    }
    pub fn pending(&self, key: u8) -> bool {
        self.piano.strike_pending(key)
    }
    pub fn silence(&mut self) {
        self.support.clear();
        self.packed = false;
        self.crown.clear();
        self.wood.clear();
        self.rim.clear();
        for mode in &mut self.board {
            mode.clear();
        }
        self.projection.clear();
        self.burst = None;
        self.piano.silence_resonance();
        self.chassis.clear();
        self.field.clear();
        for b in &mut self.banks {
            b.course.clear();
        }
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
        for (b, k) in self.banks.iter_mut().zip(&mut self.piano.keys) {
            b.side.clear();
            if self.afterglow & 64 != 0 && self.study != 0 {
                afterglow::unison(b, k.midi, 0, self.dt);
            }
            // Clear velocity-conditioned coefficients as well as coordinates.
            // Otherwise an unplayed treble key colours the next pedal chord.
            let restore = self.field_pickup && b.pickup.velocity != 0;
            b.bottom = 0;
            b.pickup.clear(&mut b.scale);
            b.winding = 0.;
            if restore {
                let pickup = self.strikes[usize::from(k.midi - 21)].pickup;
                if self.study & UNISON != 0 && (71..=73).contains(&k.midi) {
                    self.c5.strike(b, pickup[1]);
                }
                if self.decay_mask & 2 != 0 {
                    decay::readout(b, k.midi, pickup);
                }
                if self.soft_tone && self.afterglow & 64 != 0 && self.study != 0 && k.midi >= 77 {
                    // A fresh reset uses the idle third string, not the
                    // additional strike losses applied below.
                    let idle = b.side.loss;
                    Self::age(k, b, self.wear, self.dt);
                    soft::voice(k, b, self.dt, self.wear, self.decay_mask, self.material);
                    if self.scale_voice && self.decay_mask == 3 {
                        scale_voice::treble(k, b, self.register_voice == register_voice::EVEN);
                        if self.colour {
                            colour::partial(k, b, self.dt, self.wear);
                        }
                    }
                    b.side.loss = idle;
                }
            }
            if self.afterglow & 1 != 0 {
                afterglow::second(k, b, self.wear, self.dt);
            }
            b.last_hit = None;
            b.released = None;
            b.speed_loss = 0.;
            b.overlap = 0.;
            b.impact = 0.;
            b.contact_time = 0.;
            b.rebound = 0.;
            b.x.fill(0.);
            b.transverse = [0.; 2];
            b.compression = 0.;
            b.felt_last = None;
            b.felt_work = 0.;
            b.last_force = 0.;
            b.key_fall = None;
            b.partner_x = [0.; 3];
            b.partner_v = [0.; 3];
            b.fourth = [0.; 2];
            if self.modal_loss {
                // Otherwise sympathetic radiation still uses the velocity
                // of the last strike before the transport was reset.
                b.segment = 0.;
                b.segment_goal = 0.;
            }
            b.delta.fill(0.);
            b.previous = 0.;
            b.landing = 0.;
            b.bloom.clear();
            b.impulse = 0.;
            b.hit.batch = false;
            b.sync = true;
        }
    }
    pub fn control(&mut self, cc: u8, value: u8) {
        self.packed = false;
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
        // The wound overtones and final radiation never feed the bridge.
        // Only these two stages may be tiled across time. Keep both the
        // sample order of every oscillator and the sum order of each output.
        let mut inputs = [Tail::default(); TILE];
        let mut wound = [[(0., 0.); TILE]; 33];
        let full = self.field.flags.0 == horizon::ALL && self.study == 511 && self.mask == 7;
        let free = full
            && flight::pack(
                &mut self.flight,
                &self.banks,
                &self.piano,
                frames.len(),
                self.dt as f32,
                self.packed,
            );
        // A scalar step changes the bank without updating its SIMD mirror.
        self.packed = free;
        for chunk in frames.chunks_mut(TILE) {
            let work = &mut inputs[..chunk.len()];
            if free {
                for (i, (y, t)) in chunk.iter_mut().zip(&mut *work).enumerate() {
                    *y = self.step::<true, true>(t, &mut wound, i);
                }
            } else if full {
                for (i, (y, t)) in chunk.iter_mut().zip(&mut *work).enumerate() {
                    *y = self.step::<true, false>(t, &mut wound, i);
                }
            } else {
                for (i, (y, t)) in chunk.iter_mut().zip(&mut *work).enumerate() {
                    *y = self.step::<false, false>(t, &mut wound, i);
                }
            }
            if self.mask & 1 != 0 {
                for bank in [&mut self.upper, &mut self.extra]
                    .into_iter()
                    .take(if self.study & BASS != 0 { 2 } else { 1 })
                {
                    for (j, u) in bank.iter_mut().enumerate() {
                        // flight::pack proves both contact impulse and pad are
                        // zero throughout this block. Preserve the reduction order.
                        let row = &wound[j][..work.len()];
                        if free {
                            u.tile::<true>(chunk, row, self.wear, self.dt as f32);
                        } else {
                            u.tile::<false>(chunk, row, self.wear, self.dt as f32);
                        }
                    }
                }
            }
            for (y, t) in chunk.iter_mut().zip(&*work) {
                self.finish(y, t);
            }
        }
        if free {
            for (group, banks) in self.flight.iter().zip(self.banks.chunks_exact_mut(4)) {
                group.store(banks);
            }
        }
    }
    #[inline(never)]
    fn step<const FULL: bool, const FREE: bool>(
        &mut self,
        tail: &mut Tail,
        wound: &mut Wound,
        sample: usize,
    ) -> Radiation {
        let study = if FULL { 511 } else { self.study };
        let mask = if FULL { 7 } else { self.mask };
        let dt = self.dt;
        let p = &mut self.piano;
        let f = if FULL {
            Flags(horizon::ALL)
        } else {
            self.field.flags
        };
        let mut drive = [0.; 3];
        let mut edge = 0.;
        let was = p.pedal;
        p.pedal += (p.target - p.pedal).clamp(-dt / p.p[15], dt / p.p[8]);
        if was != p.pedal && p.pedal == p.target && (p.target == 0. || p.target == 1.) {
            self.knocks[2].v += if p.target == 0. { -0.0015 } else { 0.001 };
        }
        let rest = 1. - ((p.pedal - Piano::DAMPER_START) / 0.75).clamp(0., 1.);
        let closing = (was - p.pedal).max(0.) / dt;
        if f.on(96) {
            self.field.tail += (p.pedal as f32 - self.field.tail) * (dt as f32 / 0.033);
        }
        let mut y = [0f32; 3];
        let mut force = [0f32; J];
        let mut zones = [0.; 2];
        let mut impact = 0.;
        let mut board_load = 0.;
        let mut rocking = 0.;
        let mut crown_load = 0.;
        let mut rim_load = 0.;
        let (mut rail_load, mut case_load) = (0., 0.);
        let mut rail = 0.;
        let satellite = study & (UNISON | DUPLEX) != 0;
        let panel = p.panel.map(|r| r.x as f32);
        let mut loads = [0f32; 2];
        let ends = self.support.position;
        if FREE {
            for (index, group) in self.flight.iter_mut().enumerate() {
                group.run(
                    index * 4 + 21,
                    ends[usize::from(index >= 14)],
                    &mut loads[usize::from(index >= 14)],
                    &panel,
                    &mut force,
                    &mut drive,
                    &mut zones,
                    &mut y,
                    self.voicing & 32 != 0,
                );
            }
        } else {
            for (b, k) in self.banks.iter_mut().zip(p.keys.iter_mut()) {
                // A held key with an already raised damper has zero target
                // even during half pedal, sostenuto and pedal transitions.
                // Keep speed loss and the emergency cut active.
                let mut loss = if k.held && k.env == 0. {
                    b.speed_loss + if p.tick < k.cut_until { 50. } else { 0. }
                } else {
                    let mut target =
                        if k.held || k.captured || k.midi >= if b.mechanism { 90 } else { 89 } {
                            0.
                        } else {
                            rest
                        };
                    if f.on(94) {
                        target += b.course.half * target * (1. - target) * 4.;
                    }
                    if f.on(96) && self.field.tail > p.pedal as f32 {
                        target *= 1. - 0.32 * (f64::from(self.field.tail) - p.pedal);
                    }
                    if f.on(98) && k.captured && !k.held {
                        target = 0.028 * (1. - p.pedal);
                    }
                    // Key and pedal independently support the damper. Derive
                    // key travel from elapsed time even across packed blocks.
                    let mut rate = b.release;
                    if self.history & 8 != 0 && target > 0. {
                        let fall = b.key_fall.map_or(1., |(t, start)| {
                            (start + (p.tick.saturating_sub(t) as f64 * p.dt) * b.release / 0.018)
                                .min(1.)
                        });
                        target = target.min(fall);
                        rate +=
                            (1. - rate) * ease((fall - target) / 0.2).max(ease((fall - 0.8) / 0.2));
                    }
                    if target != k.env {
                        let next = k.env
                            + (target - k.env).clamp(
                                -dt / 0.007,
                                dt * rate * if f.on(95) { 1. + 0.018 * closing } else { 1. }
                                    / if b.mechanism {
                                        0.022 - 0.00008 * f64::from(k.midi - 21)
                                    } else {
                                        0.018
                                    },
                            );
                        let impact_rate = if self.history & 8 != 0 {
                            // Scale impulse by actual inward travel, limited by
                            // available closure speed and the existing velocity bound.
                            ((next - k.env).max(0.) * 0.021 / dt).min(rate)
                        } else {
                            b.release
                        };
                        if k.env < 0.68 && next >= 0.68 {
                            self.knocks[1].v += 0.00019 * impact_rate as f32;
                            // Transfer a single impulse on contact. Continuous
                            // forcing at string frequency over-excites bass modes.
                            if b.board_gain != 0. && !self.coupled {
                                let speed = (b.delta[0] * b.delta[0]
                                    + b.spring[0] * b.x[0] * b.x[0])
                                    .sqrt();
                                board_load += 2.
                                    * impact_rate as f32
                                    * speed
                                    * b.board_gain
                                    * k.string.mass as f32
                                    / dt as f32;
                            }
                        }
                        // Spread transfer over damper travel instead of a
                        // threshold. A partial closure transfers a fraction.
                        if self.coupled
                            && next > k.env
                            && b.board_gain != 0.
                            && next > 0.46
                            && k.env < 0.74
                        {
                            let fraction = ease((next - 0.46) / 0.28) - ease((k.env - 0.46) / 0.28);
                            let power =
                                |j: usize| b.delta[j] * b.delta[j] + b.spring[j] * b.x[j] * b.x[j];
                            let speed = (0.5 * (power(0) + power(K))).sqrt();
                            let impulse = 4.
                                * fraction as f32
                                * speed
                                * impact_rate as f32
                                * b.board_gain
                                * k.string.mass as f32
                                / dt as f32;
                            board_load += impulse;
                            rocking += impulse * b.board_position;
                        }
                        k.env = next;
                    }
                    let mut loss = (50. * k.env * k.env) as f32
                        + b.speed_loss
                        + if p.tick < k.cut_until { 50. } else { 0. };
                    if f.on(95) && closing > 0. {
                        loss *= 1. + 0.012 * closing as f32 * k.env as f32;
                    }
                    if f.on(93) && k.env > 0. {
                        let speed = (b.delta[0] / dt as f32).abs();
                        loss *= 0.87 + 0.32 / (1. + speed * 4.);
                    }
                    loss
                };
                let port = usize::from(k.midi >= 77);
                let xb = project(&b.projection, &panel) + ends[port];
                let displacement =
                    dot(&b.bridge, &b.x) + if satellite { b.side.reaction() } else { 0. };
                let motion = displacement - b.previous;
                b.previous = displacement;
                let reaction = displacement - b.correction * xb;
                loads[port] += reaction;
                for j in 0..J {
                    force[j] += b.projection[j] * reaction;
                }

                // During contact the hammer solver owns primary velocity.
                // Postpone reciprocal exchange until both states can retain it.
                let in_contact = k.stroke.is_some_and(|s| s.tick < p.tick + u64::from(p.sub));
                if b.junction != 0. {
                    let [x, v] = b.transverse;
                    let slip = if self.history & 2 != 0 && in_contact {
                        0.
                    } else {
                        b.junction * (b.delta[2] - v)
                    };
                    b.delta[2] -= slip;
                    let a = -b.transverse_g * x;
                    let drag = b.transverse_d + loss * b.pad[2];
                    let v = (v + slip) + (a - drag * ((v + slip) + 0.5 * a));
                    b.transverse = [x + v, v];
                }
                let mut extra = [0f32; 3];
                if b.resistance[0] > 0. {
                    for (j, out) in extra.iter_mut().enumerate() {
                        let x = b.partner_x[j];
                        let v = b.partner_v[j];
                        let slip = if in_contact {
                            0.
                        } else {
                            b.resistance[j] * (b.delta[j + 3] - v)
                        };
                        b.delta[j + 3] -= slip;
                        let next = v + slip / 2.0;
                        let a = -b.partner_g[j] * x;
                        let drag = b.partner_d[j] + loss * b.pad[j + 3];
                        let v = next + (a - drag * (next + 0.5 * a));
                        b.partner_x[j] = x + v;
                        b.partner_v[j] = v;
                        *out = v * (-0.1);
                    }
                }
                if b.fourth_link != 0. {
                    let [x, v] = b.fourth;
                    let slip = if in_contact {
                        0.
                    } else {
                        b.fourth_link * (b.delta[3] - v)
                    };
                    b.delta[3] -= slip;
                    let a = -b.fourth_g * x;
                    let drag = b.fourth_d + loss * b.pad[3];
                    let v = (v + slip) + (a - drag * ((v + slip) + 0.5 * a));
                    b.fourth = [x + v, v];
                }
                let v = if k.midi >= 31 {
                    0.5 * (b.delta[0] + b.delta[K] - b.second * (b.delta[1] + b.delta[K + 1]))
                } else {
                    b.delta[0] - b.second * b.delta[1]
                };
                // Share the strike-dependent pickup ramp; the packed solver
                // can only take over once this transition has settled.
                if b.rail_weight != 0. && b.pickup.left != 0 {
                    b.segment += (b.segment_goal - b.segment) / f32::from(b.pickup.left);
                }
                b.pickup.advance(&mut b.scale);
                let bridge_sound = 0.00032 * b.scale * motion;
                #[cfg(feature = "path-probe")]
                if self.trace_key == k.midi {
                    let r = 1. / dt as f32;
                    self.trace = [
                        b.delta[0] * r,
                        b.delta[K] * r,
                        b.delta[1] * r,
                        b.delta[K + 1] * r,
                        reaction,
                        bridge_sound,
                    ];
                }
                let mut direct = b.radiation * v + bridge_sound;
                if b.lobe != 0. {
                    direct += b.lobe
                        * (b.aperture * b.delta[2]
                            - 0.84 * (b.delta[3] + 0.45 * b.fourth[1] + extra[0])
                            + 0.64 * (b.delta[4] + extra[1])
                            - 0.45 * (b.delta[5] + extra[2]));
                }
                if b.slope != 0. {
                    direct += b.radiation
                        * b.slope
                        * (b.delta[0] - b.delta[K] - b.second * (b.delta[1] - b.delta[K + 1]));
                }
                if b.segment != 0. {
                    let v = &b.delta;
                    direct += b.segment
                        * (b.footprint[0] * (v[4] - v[5])
                            + b.footprint[1] * (v[6] - v[7])
                            + b.footprint[2] * (v[8] - v[9])
                            + b.footprint[3] * (v[10] - v[11])
                            + b.footprint[4] * (v[12] - v[13]));
                }
                if b.winding != 0. {
                    let v = &b.delta;
                    direct += b.winding
                        * (((v[4] - v[5]) + (v[6] - v[7]))
                            + ((v[8] - v[9]) + (v[10] - v[11]))
                            + (v[12] - v[13]));
                }
                let base = (b.delta[0] + b.delta[K]) * 0.5;
                b.impulse = 0.;
                if !in_contact || !b.contact_step(k, p.tick, p.sub, dt, p.soft, xb, loss) {
                    if !b.course.silent && f.group(0) {
                        let (bend, drag) = b.course.bend();
                        for j in [0, K] {
                            b.delta[j] -= bend * b.spring[j] * b.x[j];
                        }
                        if f.on(60) && k.midi >= 31 {
                            let force = 0.00035 * b.spring[0] * (b.x[0] - b.x[K]);
                            b.delta[0] -= force;
                            b.delta[K] += force;
                        }
                        // Viscous transfer between the two halves of the second
                        // partial. Equal and opposite impulses leave the mean alone.
                        // Exchange for both split partials during free motion.
                        let diff = b.differential * (b.delta[0] - b.delta[K]);
                        b.delta[0] -= diff;
                        b.delta[K] += diff;
                        if b.exchange != 0. {
                            let slip = b.exchange * (b.delta[1] - b.delta[K + 1]);
                            b.delta[1] -= slip;
                            b.delta[K + 1] += slip;
                        }
                        loss += drag;
                    }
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
                        self.knocks[0].v += if self.concert.on(244) && k.held {
                            0.75 * b.impact
                        } else {
                            b.impact
                        };
                        if k.held {
                            rail += b.impact * 0.18;
                        }
                    }
                }
                // pad[0] already contains 2*dt. Follow the physical damper only.
                // Free SIMD blocks require env == 0 and keep their existing loss.
                let mut auxiliary_pad = 2. * dt as f32 * loss * b.pad[0];
                if self.study_release && k.env > 0. {
                    auxiliary_pad += b.auxiliary_damping * 50. * (k.env * k.env) as f32 * b.pad[0];
                }
                if satellite {
                    direct += b.radiation
                        * b.side.advance(
                            xb,
                            b.impulse,
                            auxiliary_pad,
                            if b.mechanism { p.soft as f32 } else { 0. },
                            base,
                        );
                }
                if f.group(0) {
                    direct += b.course.ring(b.impulse, direct, auxiliary_pad);
                }
                if self.voicing & 32 != 0 {
                    direct *= b.bloom.read();
                }
                if f.0 != 0 {
                    drive[if k.midi < 49 {
                        0
                    } else if k.midi < 77 {
                        1
                    } else {
                        2
                    }] += direct;
                    edge += b.course.rebound;
                    b.course.rebound = 0.;
                }
                if mask & 1 != 0 && k.midi < 54 {
                    let pad = if p.tick < k.cut_until { 50. } else { 0. };
                    wound[usize::from(k.midi - 21)][sample] =
                        (b.impulse, 50. * (k.env * k.env) as f32 + pad);
                }
                if self.projection.mask != 0 {
                    rail_load += b.rail_gain * b.impulse;
                    case_load += b.case_gain * b.impulse;
                }
                board_load += b.board_gain * b.impulse;
                if self.coupled {
                    rocking += b.board_position * b.board_gain * b.impulse;
                }
                crown_load += b.crown_gain * b.impulse;
                if self.afterglow & 32 != 0 {
                    rim_load += b.rim_gain * b.impulse;
                }
                if study & BODY != 0 {
                    zones[usize::from(k.midi >= 49)] += bridge_sound;
                    impact += b.impulse * b.radiation * dt as f32 * 0.18 / k.string.mass as f32;
                }
                if study & FIELD != 0 {
                    let pan = b.side.pan();
                    y[0] += direct * (1. - pan);
                    y[1] += direct * pan;
                } else {
                    y[usize::from(k.midi >= 64)] += direct;
                }
            }
        }
        #[cfg(feature = "path-probe")]
        {
            tail.stage[0] = y;
        }
        if study & BODY != 0 {
            y[2] += self.body.sample(zones[0], zones[1], impact);
        }
        if self.experiment & 8 != 0 {
            y[2] += self
                .crown
                .radiate(crown_load, grand::Profile(self.study_mask).on(197));
        }
        if self.concert.on(241) {
            // The rib pickup and bridge pickup have opposite polarity.
            y[2] -= 0.062 * zones[1];
        }
        y[2] += self.wood.sample(self.concert, crown_load, rail);
        // EXP-PNO-1766. Feed-forward modal radiation from hammer and
        // damper impulses. Frequencies and time constants are estimates.
        // EXP-PNO-1772: two approximate shape functions, uniform load
        // and signed first moment along the bridge, share one mode bank.
        if self.study_stage {
            for ((mode, gain), (a, b)) in self
                .board
                .iter_mut()
                .zip([0.53, -0.8, 0.84, -0.58, 0.57, -0.55, 0.49, -0.4, 0.4, -0.3])
                .zip([
                    (0.8, 0.),
                    (0.25, 1.3),
                    (0.16, -1.25),
                    (0.78, 0.4),
                    (0.58, -0.6),
                    (0.88, 0.28),
                    (0.52, -0.9),
                    (0.68, 0.5),
                    (0.42, -1.),
                    (0.84, 0.3),
                ])
            {
                let load = if self.coupled {
                    a * board_load + b * rocking
                } else {
                    board_load
                };
                mode.v += 0.0155 * gain * load;
                y[2] += mode.sample();
            }
        }
        #[cfg(feature = "path-probe")]
        {
            tail.stage[1] = y;
        }
        if self.afterglow & 32 != 0 {
            y[2] += self.rim.read(rim_load);
        }
        #[cfg(feature = "path-probe")]
        {
            tail.stage[2] = y;
        }
        p.tick += u64::from(p.sub);
        if self.support.mask & 3 != 0 {
            self.support.advance(loads);
        }
        let frame: f64 = p.panel.iter().map(|r| r.x * r.c * 0.17).sum();
        let mount = p.kb * (frame - p.floor.x);
        p.floor.step(mount, dt, 0.);
        for (j, r) in p.panel.iter_mut().enumerate() {
            let compression = if f.on(102) {
                1. + 0.012 * (force[j] as f64).abs().min(5.)
            } else {
                1.
            };
            r.step(force[j] as f64 / compression - mount * 0.17 * r.c, dt, 0.);
            y[2] += (0.128 * r.v * p.readout[j]) as f32;
        }
        #[cfg(feature = "path-probe")]
        {
            tail.stage[3] = y;
        }
        for m in &mut self.knocks {
            y[2] += self.mechanical * m.sample();
        }
        #[cfg(feature = "path-probe")]
        {
            tail.stage[4] = y;
        }
        if self.projection.mask != 0 {
            self.projection.emit(&mut y, rail_load, case_load);
        }
        #[cfg(feature = "path-probe")]
        {
            tail.stage[5] = y;
        }
        tail.drive = drive;
        tail.edge = edge;
        y
    }
    fn finish(&mut self, y: &mut Radiation, tail: &Tail) {
        let dt = self.dt;
        #[cfg(feature = "path-probe")]
        {
            self.last_paths[..6].copy_from_slice(&tail.stage);
            self.last_paths[6] = *y;
        }
        let drive = tail.drive;
        let edge = tail.edge;
        if self.field.flags.0 != 0 {
            self.field.output(
                y,
                drive,
                edge,
                ((0.5 + 0.04 * (self.environment.0 - 20.)) * 0.606 * 0.32 / (344. * 344. * dt))
                    as f32,
            );
        }
        #[cfg(feature = "path-probe")]
        {
            if self.field.flags.0 != 0 {
                self.last_paths[7] = self.field.plate_out;
                self.last_paths[8] = self.field.case_out;
            } else {
                self.last_paths[7] = *y;
                self.last_paths[8] = *y;
            }
            self.last_paths[9] = *y;
        }
        if self.trials.0 >> 10 != 0 {
            self.chassis.radiate(drive, y);
        }
        #[cfg(feature = "path-probe")]
        {
            self.last_paths[10] = *y;
            for i in (1..11).rev() {
                for j in 0..3 {
                    self.last_paths[i][j] -= self.last_paths[i - 1][j];
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duplex_enters_packed_free_flight() {
        let mut p = Live::new(48000, 2., 1.).unwrap();
        p.history_response(31);
        assert!(p.prepare_profile(1761));
        p.reset();
        p.control(64, 127);
        for n in 21..=108 {
            assert!(p.score_on(n, 50));
        }
        let mut active = false;
        for _ in 0..375 {
            p.process(&mut [[0.; 3]; 128]);
            active |= p.packed && p.banks[68 - 21].partner_v.iter().any(|v| v.abs() > 1e-13);
        }
        assert!(active);
    }

    #[test]
    fn history_no_one_way_transfer_during_contact() {
        let mut p = Live::new(48000, 2., 1.).unwrap();
        p.history_response(15);
        assert!(p.prepare_profile(1761));
        p.reset();
        assert!(p.score_on(68, 100));
        let i = 68 - 21;
        p.process(&mut [[0.; 3]; 656]);
        assert!(p.piano.keys[i].stroke.is_some());
        let b = &p.banks[i];
        assert!(b.delta[3].abs() > 1e-11 && b.fourth_link > 0.);
        assert_eq!(b.fourth, [0.; 2]);
        assert_eq!(b.transverse, [0.; 2]);
        p.process(&mut [[0.; 3]; 800]);
        assert!(p.banks[i].fourth[0] != 0.);
    }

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
    pub fn contacts(&self, key: u8) -> u32 {
        self.banks[usize::from(key - 21)].course.touches
    }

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
        self.packed = false;
        for b in &mut self.banks {
            b.projection[j] = 0.;
        }
        self.piano.readout[j] = 0.;
    }
    /// Remove a modal bridge link in both directions and its static load.
    pub fn omit_link(&mut self, key: u8, i: usize) {
        self.packed = false;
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
    fn pitch_audit_1527() {
        let mut p = Live::new(48000, 2., 1.).unwrap();
        assert!(p.prepare_profile(1527));
        for a in [440, 442] {
            p.set_environment(20., 50., 0., a).unwrap();
            for (i, b) in p.banks.iter().enumerate() {
                let k = (i + 21) as u8;
                let f = |g: f32| (0.5 * f64::from(g).sqrt()).asin() / (PI * p.dt);
                let target = f64::from(a) * 2f64.powf((f64::from(k) - 69.) / 12.);
                let mut voices = [f(b.spring[0]), f(b.spring[K]), f(b.side.third_spring())];
                let strings = match k {
                    21..=30 => 1,
                    31..=48 => 2,
                    _ => 3,
                };
                let voices = &mut voices[..strings];
                voices.sort_by(f64::total_cmp);
                let centre = voices.iter().product::<f64>().powf(1. / strings as f64);
                let stretch = 1200. * Scale::stretch(k).log2();
                let offset = 1200. * (centre / target).log2();
                let span = voices[strings - 1] - voices[0];
                // EXP250 adds a fixed treble rise over the stiffness stretch.
                // Allow the small key-dependent stress and unison corrections.
                let key = f64::from(k);
                let extra = 7. * ease((key - 75.) / 9.) + 15. * ease((key - 95.) / 11.);
                assert!((offset - stretch - extra).abs() < 0.55, "A={a}, key={k}");
                assert!(span.is_finite() && span < 2., "A={a}, key={k}");
                if std::env::var_os("HLJOMR_PITCH_CSV").is_some() {
                    println!("pitch,{a},{k},{stretch:.6},{offset:.6},{span:.6}");
                }
            }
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
        self.packed = false;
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

#[cfg(test)]
mod horizon_tests {
    use super::{
        Live,
        horizon::{ALL, bit},
    };
    fn setup(rate: u32) -> Live {
        let mut p = Live::new(rate, 2., 1.).unwrap();
        p.registers(7);
        p.study(511);
        p.horizon(ALL, 36, true);
        p
    }
    #[test]
    fn adjacent_chord_is_not_a_glissando() {
        let mut p = setup(48000);
        p.action(0., 0., 1.);
        for k in 21..=108 {
            p.note_on(k, 127);
        }
        let mut out = [[0.; 3]; 576];
        p.process(&mut out);
        assert!(out.iter().flatten().all(|x| *x == 0.));
        p.process(&mut out);
        assert!(out.iter().flatten().any(|x| x.abs() > 0.001));
    }
    #[test]
    fn recontact_has_a_separate_effect() {
        let mut p = setup(48000);
        let mut a = vec![[0.; 3]; 1600];
        let mut b = a.clone();
        p.note_on(32, 87);
        p.process(&mut a);
        assert!(p.banks[11].course.touches >= 2);
        p.reset();
        p.horizon(ALL - bit(66), 36, true);
        p.note_on(32, 87);
        p.process(&mut b);
        assert!(a != b);
    }
    #[test]
    fn preset_validation_and_time_partition() {
        let mut p = setup(48000);
        assert!(!p.horizon(ALL + 1, 36, true));
        assert!(!p.horizon(0, 37, true));
        assert!(!p.hall(f32::NAN, 16., 0., 1.));
        for fast in [false, true] {
            assert!(p.horizon(ALL, 36, fast));
            assert!(p.hall(0.6, 15., 0.9, 0.7));
            let mut a = vec![[0.; 3]; 9000];
            let mut b = a.clone();
            p.reset();
            p.note_on(60, 110);
            p.process(&mut a);
            p.reset();
            p.note_on(60, 110);
            for buf in b.chunks_mut(97) {
                p.process(buf);
            }
            assert!(a == b);
        }
    }
    #[test]
    fn rates_pedals_and_wake() {
        for rate in [44100, 48000, 88200, 96000, 176400, 192000] {
            let mut p = setup(rate);
            p.set_environment(35., 80., 96., 442).unwrap();
            p.action(1., 1., 1.);
            let mut out = vec![[0.; 3]; rate as usize / 24];
            for i in 0..4 {
                p.control(64, [0, 59, 120, 0][i]);
                p.control(67, [0, 0, 127, 0][i]);
                for key in 21..=108 {
                    p.note_on(key, 127);
                }
                p.process(&mut out);
                assert!(out.iter().flatten().all(|v| v.abs() < 2.), "{rate} {i}");
                for k in 21..=108 {
                    p.release(k, 120);
                }
            }
            p.control(120, 0);
            p.process(&mut out);
            assert!(p.banks.iter().all(|b| b.course.silent));
            assert!(out.iter().flatten().all(|v| *v == 0.));
            p.note_on(60, 40);
            p.process(&mut out);
            assert!(!p.banks[39].course.silent);
        }
    }
}

#[test]
fn score_keeps_short_strikes_in_flight() {
    for rate in [44100, 48000, 96000] {
        let mut p = Live::new(rate, 2., 1.).unwrap();
        assert!(p.prepare_profile(1750));
        for score in [true, false] {
            p.reset();
            assert!(p.note_on(87, 72));
            p.process(&mut [[0.; 3]; 48]);
            if score {
                p.score_release(87, 64);
            } else {
                p.release(87, 64);
            }
            assert_eq!(p.pending(87), score);
            assert!(!p.piano.keys[87 - 21].held);
            let mut out = vec![[0.; 3]; rate as usize / 20];
            p.process(&mut out);
            assert!(out.iter().flatten().all(|x| x.is_finite()));
            assert_eq!(p.banks[87 - 21].contact_time > 0., score);
        }
    }
}

#[test]
fn repeated_score_event_preserves_stronger_pending_hammer() {
    let mut p = Live::new(48000, 2., 1.).unwrap();
    assert!(p.prepare_profile(1750));
    for (first, second) in [(59, 5), (16, 37), (77, 77)] {
        p.reset();
        assert!(p.note_on(87, first));
        let start = p.piano.keys[66].stroke.unwrap();
        p.process(&mut [[0.; 3]; 125]);
        p.score_release(87, 64);
        assert!(p.score_on(87, second));
        let k = &p.piano.keys[66];
        assert!(k.held);
        assert_eq!(p.banks[66].pickup.velocity, first.max(second));
        if first >= second {
            let hit = k.stroke.unwrap();
            assert_eq!(hit.tick, start.tick);
            assert_eq!(hit.hit, start.hit);
        }
        p.process(&mut [[0.; 3]; 1500]);
        assert!(p.banks[66].contact_time > 0.);
        p.score_release(87, 64);
        assert!(!p.piano.keys[66].held);
    }
}
