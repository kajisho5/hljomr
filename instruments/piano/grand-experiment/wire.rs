//! Travelling velocity waves [m/s]. Every path has at least one sample.
//! Fractional delay and dispersion are lossless. Loss FIR is a convex average.
use std::f64::consts::{PI, TAU};
pub fn pitch(key: u8) -> f64 {
    440. * 2f64.powf((key as f64 - 69.) / 12.)
}
pub fn count(key: u8) -> usize {
    if key < 31 {
        1
    } else if key < 46 {
        2
    } else {
        3
    }
}
pub struct Path {
    line: Vec<f64>,
    pos: usize,
    coeff: f64,
    buf: [f64; 6],
    frac: f64,
    state: f64,
    loss: f64,
    blur: f64,
    extra: f64,
    hist: [f64; 2],
    phases: Option<Box<Phases>>,
}

// The optional FIR uses one independent pair of memories per 48 kHz phase.
// Allocate only for loss-bearing paths running at 2x or 4x.
struct Phases {
    past: [[f64; 2]; 4],
    next: usize,
    mask: usize,
}
fn phase(a: f64, w: f64) -> f64 {
    2. * (((1. - a) / (1. + a)) * (w / 2.).tan()).atan() / w
}
impl Path {
    // Match fundamental phase; solve low-frequency cubic group dispersion.
    // B is effective stiffness, not a measured scale specification.
    pub fn new(sr: f64, period: f64, b: f64, loss: f64, blur: f64) -> Self {
        Self::leg(sr, period, period, b, loss, blur)
    }
    fn leg(sr: f64, period: f64, full: f64, b: f64, loss: f64, blur: f64) -> Self {
        let w = TAU / full;
        let n = 6.;
        let coef = if b > 0. {
            let mut d = (6. * period * b / (w * w * n)).cbrt().max(1.);
            for _ in 0..6 {
                d -= (d * d * d - d - 6. * period * b / (w * w * n)) / (3. * d * d - 1.);
            }
            d = d.min((period - 3.) / n);
            (1. - d) / (1. + d)
        } else {
            1.
        };
        let rem = period - n * phase(coef, w) - if blur > 0. { 1. } else { 0. };
        let len = rem.floor() as usize;
        assert!(len >= 1);
        let q = ((rem - len as f64) * w * 0.5).tan() / (w * 0.5).tan();
        let frac = (1. - q) / (1. + q);
        assert!((0.0..=1.).contains(&blur) && loss <= 1. && sr >= 48000.);
        Self {
            line: vec![0.; len],
            pos: 0,
            coeff: coef,
            buf: [0.; 6],
            frac,
            state: 0.,
            loss,
            blur,
            extra: 0.,
            hist: [0.; 2],
            phases: None,
        }
    }
    // Setup only. Shift D-1 delay samples from the line into the FIR,
    // preserving the fundamental phase and the fractional allpass.
    fn rate_fir(&mut self, sr: f64, blur48: f64) {
        assert!(matches!(sr, 48000. | 96000. | 192000.));
        if self.phases.is_some() || sr == 48000. {
            return;
        }
        let stride = (sr / 48000.) as usize;
        assert!(self.pos == 0 && self.line.len() >= stride && self.blur > 0.);
        self.line.truncate(self.line.len() - (stride - 1));
        self.blur = blur48;
        self.phases = Some(Box::new(Phases {
            past: [[0.; 2]; 4],
            next: 0,
            mask: stride - 1,
        }));
    }
    #[inline]
    fn felt(&mut self, d: f64, sr: f64, wire_factor: f64) {
        let ratio = if self.phases.is_some() {
            1.
        } else {
            (sr / 48000.).powi(2)
        };
        self.blur =
            ((0.052 * ratio).min(0.85) * wire_factor + self.extra + 0.36 * d * ratio).min(0.94);
    }
    #[inline]
    pub fn read(&self) -> f64 {
        self.line[self.pos]
    }
    #[inline]
    pub fn send(&mut self, mut x: f64) {
        if self.blur > 0. {
            let hist = if let Some(p) = &mut self.phases {
                let slot = p.next;
                p.next = (slot + 1) & p.mask;
                &mut p.past[slot]
            } else {
                &mut self.hist
            };
            let z = hist[0] + self.blur * (0.5 * (x + hist[1]) - hist[0]);
            *hist = [x, hist[0]];
            x = z;
        }
        if self.coeff != 1. {
            for t in &mut self.buf {
                let y = self.coeff * x + *t;
                *t = x - self.coeff * y;
                x = y;
            }
        }
        let out = self.frac * x + self.state;
        self.state = x - self.frac * out;
        self.line[self.pos] = out * self.loss;
        self.pos += 1;
        if self.pos == self.line.len() {
            self.pos = 0;
        }
    }
}

impl Path {
    fn storage(&self) -> f64 {
        fn ap(x: f64, c: f64) -> f64 {
            if c.abs() == 1. {
                0.
            } else {
                x * x / (1. - c * c)
            }
        }
        let fir =
            |h: [f64; 2]| (1. - self.blur * 0.5) * h[0] * h[0] + self.blur * 0.5 * h[1] * h[1];
        self.line.iter().map(|x| x * x).sum::<f64>()
            + self.buf.iter().map(|x| ap(*x, self.coeff)).sum::<f64>()
            + ap(self.state, self.frac)
            + self
                .phases
                .as_ref()
                .map_or_else(|| fir(self.hist), |p| p.past.iter().map(|h| fir(*h)).sum())
    }
    // Change the flat log loss and FIR curvature separately, at setup.
    fn material(&mut self, flat: f64, extra: f64) {
        assert!(flat >= 0. && flat.is_finite() && extra >= 0. && extra.is_finite());
        if flat != 1. {
            self.loss = self.loss.powf(flat);
        }
        self.extra = extra;
    }
}
impl Wire {
    pub fn material(&mut self, flat: f64, extra: f64) {
        self.short.material(flat, extra);
        if let Some(x) = &mut self.lateral {
            x.short.material(flat, extra);
        }
    }
    // Counterfactual at rest, retaining geometry, loss and time index.
    pub fn diagnostic_rest(&mut self) {
        for path in [&mut self.short, &mut self.out, &mut self.back] {
            path.line.fill(0.);
            path.buf.fill(0.);
            path.hist.fill(0.);
            path.state = 0.;
            if let Some(ph) = &mut path.phases {
                ph.past.fill([0.; 2]);
            }
        }
        assert_eq!(self.stretch.factor, 0.);
        self.stretch.state = 0.;
        self.hit = 0.;
        self.q = 0.;
        if let Some(other) = &mut self.lateral {
            other.diagnostic_rest();
        }
    }
    pub fn axes(&self) -> [f64; 2] {
        [
            self.out.read(),
            self.lateral.as_ref().map_or(0., |x| x.out.read()),
        ]
    }
    pub fn energy(&self, sr: f64) -> [f64; 2] {
        let e = |x: &Wire| {
            x.z * (x.short.storage() + x.out.storage() + x.back.storage() + x.stretch.state.powi(2))
                / sr
        };
        [e(self), self.lateral.as_ref().map_or(0., |x| e(x))]
    }
}
impl Return {
    pub fn material(&mut self, flat: f64, extra: f64) {
        if let Some(x) = &mut self.legs {
            x.short.material(flat, extra);
        }
    }
}
fn scale(key: u8) -> (f64, f64, f64) {
    let f = pitch(key);
    let length = (0.67 * 2f64.powf((60. - key as f64) / 12.7)).min(2.05);
    let tension = if key < 46 { 820. } else { 725. };
    let z = tension / (2. * length * f);
    let diameter = (tension / (7850. * PI * (length * f).powi(2)))
        .sqrt()
        .min(0.00122);
    let b = PI.powi(3) * 2.0e11 * diameter.powi(4) / (64. * tension * length * length);
    (z, length, b)
}
fn spread(n: usize, i: usize) -> f64 {
    match n {
        1 => 0.,
        2 => [-0.17, 0.17][i],
        _ => [-0.38, 0.07, 0.31][i],
    }
}
// A variable delay in place of one integer sample. Its memory is
// energy-normalized even while the coefficient changes.
#[derive(Default)]
struct Stretch {
    state: f64,
    coeff: f64,
    factor: f64,
    smooth: f64,
    shorten: f64,
}
impl Stretch {
    fn observe(&mut self, power: f64) {
        let target = (self.factor * power).min(0.85);
        self.shorten += self.smooth * (target - self.shorten);
        self.coeff = self.shorten / (2. - self.shorten);
    }
    fn apply(&mut self, x: f64) -> f64 {
        if self.factor == 0. {
            return x;
        }
        let a = self.coeff;
        let b = (1. - a * a).sqrt();
        let y = a * x + b * self.state;
        self.state = b * x - a * self.state;
        y
    }
}
pub struct Wire {
    stretch: Stretch,
    short: Path,
    out: Path,
    back: Path,
    pub z: f64,
    pub q: f64,
    pub gap: f64,
    pub speed: f64,
    pub length: f64,
    pub hit: f64,
    lateral: Option<Box<Wire>>,
    strike: (f64, f64),
    port: (f64, f64),
}
impl Wire {
    pub fn new(sr: f64, key: u8, i: usize, locked: bool, two: bool) -> Self {
        Self::trial(sr, key, i, locked, two, 0.126, 1.)
    }
    pub fn trial(
        sr: f64,
        key: u8,
        i: usize,
        locked: bool,
        two: bool,
        pos: f64,
        spread_ratio: f64,
    ) -> Self {
        Self::geometry(sr, key, i, locked, two, pos, spread_ratio, 0.)
    }
    // EXP-PNO-1852. Common register-wide sensitivity to effective end
    // stiffness. Match the fundamental period despite different dispersion.
    pub fn geometry(
        sr: f64,
        key: u8,
        i: usize,
        locked: bool,
        two: bool,
        pos: f64,
        spread_ratio: f64,
        contrast: f64,
    ) -> Self {
        assert!(contrast.is_finite() && contrast.abs() <= 0.15);
        let shape = match count(key) {
            3 => [-0.5, 1., -0.5][i],
            2 => [-0.5, 0.5][i],
            _ => 0.,
        };
        let rigidity = 1. + contrast * shape;
        let mut w = Self::axis(sr, key, i, locked, false, pos, spread_ratio, rigidity);
        if two {
            w.lateral = Some(Box::new(Self::axis(
                sr,
                key,
                i,
                locked,
                true,
                pos,
                spread_ratio,
                rigidity,
            )));
            w.strike = (0.134 + 0.021 * i as f64).sin_cos();
            w.port = (0.185 - 0.035 * i as f64).sin_cos();
        }
        w
    }
    fn axis(
        sr: f64,
        key: u8,
        i: usize,
        locked: bool,
        lateral: bool,
        pos: f64,
        spread_ratio: f64,
        rigidity: f64,
    ) -> Self {
        let (z, length, b) = scale(key);
        let b = b * rigidity;
        let f = pitch(key)
            * (1.
                + if locked {
                    0.
                } else {
                    0.001 * spread_ratio * spread(count(key), i)
                });
        let f = if lateral { f * 1.00052 + 0.16 } else { f };
        let period = sr / f;
        let fraction = pos + 0.0015 * (i as f64 - 1.);
        let long = period * (1. - fraction);
        let loss = (-(((0.23 + 0.00023 * f) * if lateral { 0.65 } else { 1. }) / f)).exp();
        // Match phase at the fundamental for each leg individually.
        // Allocate bending dispersion to the two longer segments.
        let short = Path::leg(
            sr,
            period * fraction,
            period,
            0.,
            loss,
            (0.052 * (sr / 48000.).powi(2)).min(0.85),
        );
        let leg = || Path::leg(sr, 0.5 * long, period, b / (1. - fraction), 1., 0.);
        Self {
            stretch: Stretch::default(),
            short,
            out: leg(),
            back: leg(),
            z,
            q: 0.,
            gap: [0.000019, 0., 0.000041][i],
            speed: 2. * f * length,
            length,
            hit: 0.,
            lateral: None,
            strike: (0., 1.),
            port: (0., 1.),
        }
    }
    // Slowly varying geometric elongation estimated from the incoming
    // velocity power in both axes. EA = 140 kN is an effective estimate.
    pub fn stretch(&mut self, sr: f64, strength: f64) {
        assert!(strength.is_finite() && strength >= 0.);
        if strength == 0. {
            return;
        }
        assert!(self.back.pos == 0 && self.back.line.len() > 1 && self.stretch.factor == 0.);
        self.back.line.pop();
        let period = 2. * self.length * sr / self.speed;
        let tension = self.z * self.speed;
        self.stretch.factor = strength * period * 1.4e5 / (2. * tension * self.speed * self.speed);
        self.stretch.smooth = 1. - (-1. / (sr * 0.008)).exp();
        if let Some(l) = &mut self.lateral {
            l.stretch(sr, strength);
        }
    }
    pub fn steel(&mut self) {
        self.short.blur *= 0.43;
        if let Some(s) = &mut self.lateral {
            s.short.blur *= 0.55;
        }
    }
    /// Select the 48 kHz loss response at every supported rate, before playing.
    pub fn rate_fir(&mut self, sr: f64) {
        let ratio = 0.052 / (0.052 * (sr / 48000.).powi(2)).min(0.85);
        self.short.rate_fir(sr, self.short.blur * ratio);
        if let Some(s) = &mut self.lateral {
            s.short.rate_fir(sr, s.short.blur * ratio);
        }
    }
    pub fn felt(&mut self, d: f64, sr: f64, steel: bool) {
        self.short.felt(d, sr, if steel { 0.43 } else { 1. });
        if let Some(l) = &mut self.lateral {
            l.short.felt(d, sr, if steel { 0.55 } else { 1. });
        }
    }
    pub fn incident(&self) -> f64 {
        self.strike.1 * (self.short.read() + self.back.read())
            + self.strike.0 * self.lateral.as_ref().map_or(0., |s| s.incident())
    }
    pub fn arriving(&self) -> f64 {
        self.port.1 * self.out.read()
            + self.port.0 * self.lateral.as_ref().map_or(0., |s| s.arriving())
    }
    pub fn side(&self) -> f64 {
        let [v, h] = self.axes();
        self.port.1 * h - self.port.0 * v
    }
    // Work of the contact force: F*v with v = a+b+F/(2Z).
    pub fn step(&mut self, sr: f64, bridge: f64, damper: f64) {
        self.damp_axes(sr, bridge, damper, damper);
    }
    // A felt in vertical contact impedes the two polarizations differently.
    pub fn damp_axes(&mut self, sr: f64, bridge: f64, damper: f64, lateral: f64) {
        self.terminate(sr, bridge, 0., damper, lateral);
    }
    pub fn terminate(&mut self, sr: f64, bridge: f64, roll: f64, damper: f64, lateral: f64) {
        let a = self.short.read();
        let b = self.back.read();
        let u = self.out.read();
        if self.stretch.factor > 0. {
            if let Some(l) = &mut self.lateral {
                self.stretch.observe(u * u + l.out.read().powi(2));
                l.stretch.coeff = self.stretch.coeff;
            }
        }
        let pulse = 0.5 * self.hit / self.z;
        self.q += (self.incident() + pulse) / sr;
        if let Some(s) = &mut self.lateral {
            s.hit = self.hit * self.strike.0;
            s.step(sr, bridge * self.port.0 + roll * self.port.1, lateral);
        }
        let pulse = pulse * self.strike.1;
        self.short.send(-(b + pulse) * damper);
        self.out.send(a + pulse);
        self.back.send(
            self.stretch
                .apply(bridge * self.port.1 - roll * self.port.0 - u),
        );
    }
}

// Unstruck vertical waves. Transformer ratio scales both effort and flow.
// Single bridge coordinate; no separate bass-bridge propagation yet.
pub struct Return {
    path: Path,
    legs: Option<Box<Legs>>,
    coeff: f64,
    z: f64,
    pub key: u8,
    pub rate: f64,
}
// No hammer, displacement accumulator or secondary polarization. The path
// on Return is the final leg to the bridge; only two more legs are needed.
struct Legs {
    back: Path,
    short: Path,
    sr: f64,
    log_rate: f64,
}
impl Return {
    pub fn unison(sr: f64, k: u8, i: usize, center: u8) -> Self {
        let (z, _, b) = scale(k);
        let f = pitch(k) * (1. + 0.001 * spread(count(k), i));
        let a = 0.68 * (-0.026 * (k as f64 - center as f64).abs()).exp();
        let path = Path::new(
            sr,
            sr / f,
            b,
            (-0.00035 - 0.26 / f).exp(),
            (0.09 * (sr / 48000.).powi(2)).min(0.8),
        );
        Self {
            path,
            legs: None,
            coeff: a,
            z,
            key: k,
            rate: (-37. / f).exp(),
        }
    }
    /// Same primary wave as a steel, unforced Wire::trial with no lateral
    /// axis or amplitude-dependent extra loss. Outside the playable domain
    /// retain the original single-loop tuning and loss approximation.
    pub fn matched(sr: f64, k: u8, i: usize, pos: f64, spread: f64) -> Self {
        Self::geometry(sr, k, i, pos, spread, 0.)
    }
    pub fn geometry(sr: f64, k: u8, i: usize, pos: f64, spread: f64, contrast: f64) -> Self {
        if !(33..=84).contains(&k) {
            return Self::unison(sr, k, i, k);
        }
        let mut w = Wire::geometry(sr, k, i, false, false, pos, spread, contrast);
        w.steel();
        let log_rate = -34. / pitch(k);
        Self {
            path: w.out,
            legs: Some(Box::new(Legs {
                back: w.back,
                short: w.short,
                sr,
                log_rate,
            })),
            coeff: 0.68,
            z: w.z,
            key: k,
            rate: log_rate.exp(),
        }
    }
    /// Damper coefficient in inverse seconds. Leaves legacy loops unchanged.
    pub fn set_damping(&mut self, damping: f64) {
        if let Some(legs) = &mut self.legs {
            assert!(damping.is_finite() && damping >= 0.);
            legs.log_rate = -damping / pitch(self.key);
            self.rate = legs.log_rate.exp();
        }
    }
    /// Setup only. Applies to matched paths, legacy single loops and duplex.
    pub fn rate_fir(&mut self, sr: f64) {
        if let Some(legs) = &mut self.legs {
            legs.short.rate_fir(sr, 0.052 * 0.43);
        } else {
            self.path
                .rate_fir(sr, if self.key == 0 { 0.045 } else { 0.09 });
        }
    }
    pub fn duplex(sr: f64, k: u8, i: usize) -> Self {
        let (z, _, _) = scale(k);
        let f = pitch(k) * (5.035 + 0.003 * i as f64);
        let path = Path::new(sr, sr / f, 0., (-4.8 / f).exp(), 0.045);
        Self {
            path,
            legs: None,
            coeff: 0.55,
            z,
            key: 0,
            rate: 1.,
        }
    }
    pub fn set_ratio(&mut self, r: f64) {
        self.coeff = r;
    }
    pub fn z(&self) -> f64 {
        self.z * self.coeff * self.coeff
    }
    pub fn drive(&self) -> f64 {
        2. * self.z * self.coeff * self.path.read()
    }
    pub fn step(&mut self, bridge: f64, brake: f64) {
        if let Some(legs) = &mut self.legs {
            let r = if brake == 0. {
                1.
            } else if brake == 1. {
                self.rate
            } else {
                (legs.log_rate * brake).exp()
            };
            legs.short.felt(brake, legs.sr, 0.43);
            let returning = bridge * self.coeff - self.path.read();
            self.path.send(legs.short.read());
            legs.short.send(-legs.back.read() * r);
            legs.back.send(returning);
            return;
        }
        let r = 1. - brake * (1. - self.rate);
        self.path.send((self.path.read() - bridge * self.coeff) * r);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn variable_delay_is_an_isometry() {
        let mut s = Stretch {
            factor: 1.,
            smooth: 0.1,
            ..Stretch::default()
        };
        for n in 0..6000 {
            let x = (0.13 * n as f64).sin();
            s.observe(x * x);
            let before = x * x + s.state * s.state;
            let y = s.apply(x);
            assert!((before - y * y - s.state * s.state).abs() < 1e-12);
        }
    }
    #[test]
    fn stored_energy_tracks_active_strings() {
        energy_check(false);
    }
    #[test]
    fn orthogonal_reaction_work() {
        energy_check(true);
    }
    fn energy_check(roll: bool) {
        for sr in [48000., 96000., 192000.] {
            for k in [49, 68, 80] {
                let mut s = Wire::trial(sr, k, 1, false, true, 0.122, 1.18);
                s.steel();
                s.rate_fir(sr);
                s.material(0.86, 0.003 * 415. / pitch(k));
                s.felt(0., sr, true);
                let mut prev = 0.;
                for i in 0..4000 {
                    s.hit = if i < 120 {
                        ((i as f64) * 0.04).sin()
                    } else {
                        0.
                    };
                    let v = if i < 600 {
                        0.02 * (0.06 * i as f64).cos()
                    } else {
                        0.
                    };
                    let r = if roll && i < 1100 {
                        0.013 * (0.13 * i as f64).sin()
                    } else {
                        0.
                    };
                    let work = (s.hit * (s.incident() + 0.5 * s.hit / s.z)
                        - s.z * (2. * s.arriving() - v) * v
                        - s.z * (2. * s.side() - r) * r)
                        / sr;
                    s.terminate(sr, v, r, 1., 1.);
                    let total = s.energy(sr).iter().sum::<f64>();
                    assert!(total >= 0. && total <= prev + work + 1e-15);
                    prev = total;
                }
            }
        }
    }
    #[test]
    fn matched_primary_and_moving_damper() {
        for sr in [48000., 96000., 192000.] {
            for k in 33..=84 {
                let period = (sr / pitch(k)).ceil() as usize;
                for i in 0..count(k) {
                    for fixed in [false, true] {
                        let mut w = Wire::trial(sr, k, i, false, false, 0.116, 0.79);
                        w.steel();
                        let mut r = Return::matched(sr, k, i, 0.116, 0.79);
                        assert_eq!(r.coeff, 0.68);
                        if fixed {
                            w.rate_fir(sr);
                            r.rate_fir(sr);
                            r.set_ratio(0.57);
                            r.set_damping(28.);
                        }
                        let damping = if fixed { 28. } else { 34. };
                        assert_eq!(r.z(), w.z * r.coeff * r.coeff);
                        let mut peak = 0.0_f64;
                        for t in 0..6 * period {
                            let v = if t == 0 { 1. } else { 0. };
                            let d = ((t as f64 / period as f64 - 1.) / 2.).clamp(0., 1.);
                            let expected = 2. * w.z * r.coeff * w.arriving();
                            peak = peak.max(expected.abs());
                            assert!((r.drive() - expected).abs() < 1e-12, "{sr} {k} {i} {t}");
                            w.felt(d, sr, true);
                            w.step(sr, r.coeff * v, (-damping * d / pitch(k)).exp());
                            r.step(v, d);
                        }
                        assert!(peak > 0.001);
                    }
                }
            }
        }
    }
    #[test]
    fn fixed_time_fir_has_identical_taps_and_group_delay() {
        for sr in [48000., 96000., 192000.] {
            let stride = (sr / 48000.) as usize;
            for k in 21..=108 {
                let mut r = Return::matched(sr, k, 0, 0.116, 1.);
                r.rate_fir(sr);
                assert_eq!(r.coeff, 0.68);
            }
            let mut r = Return::duplex(sr, 68, 0);
            let before = r.path.line.len();
            r.rate_fir(sr);
            assert_eq!(r.path.line.len() + stride - 1, before);
            // Integer-period test isolates FIR timing from fractional delay.
            let mut p = Path::new(sr, 32. * stride as f64, 0., 1., 0.045);
            p.rate_fir(sr, 0.045);
            for d in [0., 0.36, 1.] {
                p.felt(d, sr, 0.43);
                let blur = 0.052 * 0.43 + 0.36 * d;
                for t in 0..36 * stride {
                    let expected = match t.abs_diff(32 * stride) {
                        0 => 1. - blur,
                        n if n == stride => 0.5 * blur,
                        _ => 0.,
                    };
                    assert!((p.read() - expected).abs() < 1e-14);
                    p.send(if t == 0 { 1. } else { 0. });
                }
            }
        }
    }
    #[test]
    fn passive_paths() {
        for sr in [48000., 96000., 192000.] {
            for k in 21..=108 {
                let mut a = Return::unison(sr, k, 0, 68);
                let mut e = 0.;
                for t in 0..10000 {
                    e += a.path.read().powi(2);
                    a.path.send(if t == 0 { 1. } else { 0. });
                }
                assert!(e > 0.01 && e <= 1. + 1e-10);
            }
        }
    }
}

#[test]
fn rest_clears_both_polarizations() {
    let mut w = Wire::geometry(48000., 67, 1, false, true, 0.122, 0.95, 0.);
    w.short.line[0] = 0.15;
    w.lateral.as_mut().unwrap().back.line[0] = -0.36;
    w.q = 1e-5;
    w.hit = 3.;
    assert!(w.energy(48000.).iter().all(|v| *v > 0.));
    w.diagnostic_rest();
    assert_eq!(w.energy(48000.), [0.; 2]);
    assert_eq!([w.hit, w.q, w.incident()], [0.; 3]);
}
