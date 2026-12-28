//! EXP53–112. Switchable hypotheses layered on the fixed EXP52 control.
//! SI at the hammer. Additional radiators are normalized small-signal models.
use super::{Key, Knock, PI, Scale, modes::MODES};
pub const ALL: u64 = (1 << 50) - 1;
pub const fn bit(n: u32) -> u64 {
    1u64 << (n - 53)
}
#[derive(Clone, Copy, Default)]
pub struct Flags(pub u64);
impl Flags {
    #[inline(always)]
    pub fn on(self, n: u32) -> bool {
        self.0 & bit(n) != 0
    }
    pub fn group(self, g: u32) -> bool {
        self.0 & (1023 << (10 * g)) != 0
    }
}

#[derive(Default)]
pub(super) struct Course {
    pub flags: Flags,
    pub(super) x: [f32; 4],
    pub(super) v: [f32; 4],
    pub(super) g: [f32; 4],
    pub(super) drag: [f32; 4],
    pub(super) gain: [f32; 4],
    pub envelope: f32,
    pub(super) decay: f32,
    pub(super) detune: f32,
    pub(super) loss: f32,
    pub relaxation: f64,
    pub memory: f64,
    pub left: bool,
    pub touches: u32,
    pub rebound: f32,
    pub echo: f32,
    pub silent: bool,
    pub half: f64,
    pub angle: f64,
    pub normal: f32,
    pub last: f32,
}
impl Course {
    pub fn tune(&mut self, k: &mut Key, scale: Scale, flags: Flags, dt: f64) {
        self.flags = flags;
        let s = &mut k.string;
        let f = s.w2[0].sqrt() / (2. * PI);
        let wound = scale.layers > 0;
        let key = f64::from(k.midi);
        let wear = (key * 0.73).sin();
        let end = if flags.on(58) {
            0.00021 * (1. + 0.25 * wear)
        } else {
            0.
        };
        let stress = if flags.on(62) && k.midi != 69 {
            0.00028 * wear
        } else {
            0.
        };
        self.half = 0.075 * ((key - 54.) / 36.);
        self.angle = 1. - 0.027 * (0.4 + key / 108.).powi(2);
        self.decay = (-dt / 0.071).exp() as f32;
        self.detune = if flags.on(55) {
            (0.0021 - 0.000013 * key) as f32
        } else {
            0.
        };
        self.loss = if flags.on(56) { 0.15 } else { 0. };
        if flags.on(59) && wound {
            self.loss += 0.18 * (scale.outer / scale.core - 1.) as f32;
        }
        for i in 0..14 {
            let n = (i + 1) as f64;
            let r = (1. + stress - end * (n - 1.)).powi(2);
            s.w2[i] *= r;
            if i < 2 {
                s.split[i] *= r;
            }
            if flags.on(58) {
                s.bridge[i] *= 1. - 0.002 * n;
                s.damping[i] += 0.009 * n;
            }
            if flags.on(59) && wound {
                s.damping[i] += 0.002 * n * n * (scale.outer / scale.core - 1.);
            }
            if flags.on(62) {
                s.damping[i] += 0.013 * n;
            }
            if flags.on(71) {
                s.strike[i] *= (-0.0011 * n * n).exp();
            }
        }
        let speed = (2e11f64 / 7850.).sqrt();
        // Longitudinal and torsional wave speeds for bare steel. Wound mass
        // modifies the former. Two remaining coordinates model a nearby
        // polarization and a non-speaking segment outside the duplex pair.
        let hz = [
            speed / (2. * scale.length) * (scale.core / scale.outer).sqrt(),
            (7.8e10f64 / 7850.).sqrt() / (2. * scale.length),
            f + 0.31 + 0.11 * wear,
            (1.61 + 0.04 * wear) * f,
        ];
        for i in 0..4 {
            let enabled = flags.on([53, 54, 57, 61][i]) && hz[i] < 18000.;
            let freq = hz[i].min(18000.);
            self.g[i] = (4. * (PI * dt * freq).sin().powi(2)) as f32;
            self.drag[i] =
                (2. * dt * [31., 48., 0.60 + 0.00022 * f + 0.1 * (key - 84.).max(0.), 8.][i])
                    as f32;
            self.gain[i] = if enabled {
                [0.0038, 0.0021, 0.026, 0.014][i]
            } else {
                0.
            };
            if !enabled {
                self.x[i] = 0.;
                self.v[i] = 0.;
            }
        }
        self.normal = (k.radiation_gain / s.mass) as f32;
    }
    // Keep the original 18 kHz guard. Disabled longitudinal or twist
    // modes must not fold back into the passband on short strings.
    pub fn wire(&mut self, p: super::grand::Profile, key: u8) {
        let t = super::grand::Profile::high(key) as f32;
        if p.on(195) {
            self.gain[0] *= 1. + 0.85 * t;
            self.drag[0] *= 1. + 0.33 * t;
        }
        if p.on(196) {
            self.gain[1] *= 1. + 0.62 * t;
            self.drag[1] *= 1. - 0.17 * t;
        }
    }
    pub fn clear(&mut self) {
        self.x = [0.; 4];
        self.v = [0.; 4];
        self.envelope = 0.;
        self.memory = 0.;
        self.left = false;
        self.rebound = 0.;
        self.echo = 0.;
        self.last = 0.;
        self.silent = true;
    }
    // Envelope is a proxy for slow tension increase. Apply the correction
    // to both halves after the high-rate contact phase, preserving their centre.
    #[inline(always)]
    pub fn ring(&mut self, impulse: f32, motion: f32, pad: f32) -> f32 {
        if self.silent && impulse == 0. {
            return 0.;
        }
        self.silent = false;
        let kick = impulse * self.normal;
        let edge = motion - self.last;
        self.last = motion;
        let drive = [
            kick + edge * self.envelope * 0.04,
            kick + 0.1 * edge,
            kick,
            kick + 0.035 * motion,
        ];
        let mut out = 0.;

        for i in 0..4 {
            let a = self.gain[i] * drive[i] - self.g[i] * self.x[i];
            let d = self.drag[i] + if i == 2 { pad } else { 0. };
            self.v[i] += a - d * (self.v[i] + 0.5 * a);
            self.x[i] += self.v[i];
        }
        for v in self.v {
            out += v;
        }
        self.envelope *= self.decay;
        if self.envelope < 1e-8 && {
            let mut energy = 0.;
            for i in 0..4 {
                energy += self.v[i].abs() + self.x[i].abs();
            }
            energy < 1e-11
        } {
            self.silent = true;
            self.x = [0.; 4];
            self.v = [0.; 4];
        }
        out
    }
    pub fn bend(&self) -> (f32, f32) {
        (self.detune * self.envelope, self.loss * self.envelope)
    }
    pub fn felt(&mut self, gap: f64, prev: f64, h: f64) -> f64 {
        let mut scale = 1.;
        if self.flags.on(63) {
            self.memory += (gap - self.memory) * self.relaxation;
            scale += 0.32 * (gap - self.memory) / (gap + 0.00012);
        }
        if self.flags.on(64) {
            scale += 0.09 * ((gap - prev) / (h * 2.)).clamp(-1., 1.);
        }
        if self.flags.on(66) && self.left {
            scale *= 0.69;
        }
        scale.clamp(0.38, 1.5)
    }
}

// Group the same coordinates of four modes into consecutive lanes. The
// scalar path reads the same state, including incomplete final groups.
#[derive(Default)]
#[repr(C, align(16))]
struct PanelGroup {
    x: [f32; 4],
    v: [f32; 4],
    spring: [f32; 4],
    drag: [f32; 4],
    basis: [[f32; 4]; 3],
}
impl PanelGroup {
    fn scalar(&mut self, i: usize, src: [f32; 3], board: &mut [f32; 3]) {
        let [a, b, c] = self.basis.map(|row| row[i]);
        let mut pole = Knock {
            x: self.x[i],
            v: self.v[i],
            g: self.spring[i],
            drag: self.drag[i],
        };
        pole.v += (a * src[0] + b * src[1] + c * src[2]) * (1. - pole.drag);
        let v = pole.sample();
        self.x[i] = pole.x;
        self.v[i] = pole.v;
        board[0] += v * a;
        board[1] += v * b;
        board[2] += v * c;
    }
    #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
    #[inline(always)]
    fn quartet(&mut self, src: [f32; 3], board: &mut [f32; 3]) {
        use core::arch::wasm32::*;
        let row = |r: &[f32; 4]| f32x4(r[0], r[1], r[2], r[3]);
        let input = |j: usize| f32x4_mul(row(&self.basis[j]), f32x4_splat(src[j]));
        let force = f32x4_add(f32x4_add(input(0), input(1)), input(2));
        let x = row(&self.x);
        let drag = row(&self.drag);
        let v = f32x4_add(
            row(&self.v),
            f32x4_mul(force, f32x4_sub(f32x4_splat(1.), drag)),
        );
        let v = f32x4_mul(f32x4_sub(v, f32x4_mul(row(&self.spring), x)), drag);
        let x = f32x4_add(x, v);
        let zero = f32x4_lt(f32x4_add(f32x4_abs(v), f32x4_abs(x)), f32x4_splat(1e-17));
        let lanes = |q| {
            [
                f32x4_extract_lane::<0>(q),
                f32x4_extract_lane::<1>(q),
                f32x4_extract_lane::<2>(q),
                f32x4_extract_lane::<3>(q),
            ]
        };
        self.x = lanes(v128_andnot(x, zero));
        let vs = v128_andnot(v, zero);
        self.v = lanes(vs);
        for (sum, weights) in board.iter_mut().zip(&self.basis) {
            for w in lanes(f32x4_mul(vs, row(weights))) {
                *sum += w;
            }
        }
    }
}

// Only the selected Ritz modes are stepped. Readout is reciprocal in
// the three bridge coordinates. This bank does not load the original panel.
pub(super) struct Field {
    #[cfg(feature = "path-probe")]
    pub plate_out: [f32; 3],
    #[cfg(feature = "path-probe")]
    pub case_out: [f32; 3],
    pub extended: bool,
    panels: [PanelGroup; 16],
    res: [Knock; 12],
    filter: [f32; 3],
    back: f32,
    last: f32,
    pub flags: Flags,
    pub count: usize,
    pub fast: bool,
    pub lid: f32,
    pub audience: f32,
    pub floor: f32,
    pub width: f32,
    pub warmth: f64,
    pub tail: f32,
    pub gliss: f32,
    pub last_note: Option<(u8, u64)>,
    dt: f64,
    air: f32,
}
impl Field {
    pub fn new(dt: f64) -> Self {
        let new = |_| Knock::new(dt, 80., 0.1);
        Self {
            #[cfg(feature = "path-probe")]
            plate_out: [0.; 3],
            #[cfg(feature = "path-probe")]
            case_out: [0.; 3],
            extended: false,
            panels: Default::default(),
            res: std::array::from_fn(new),
            filter: [0.; 3],
            back: 0.,
            last: 0.,
            flags: Flags(0),
            count: 24,
            fast: false,
            lid: 1.,
            audience: 0.35,
            floor: 0.7,
            width: 16.,
            warmth: 1.,
            tail: 0.,
            gliss: 0.,
            last_note: None,
            dt,
            air: 0.,
        }
    }
    pub fn tune(&mut self, temp: f64, rh: f64, hours: f64) {
        let f = self.flags;
        self.warmth =
            1. + (0.003 * (20. - temp) + 0.0038 * (50. - rh)) * (1. - (-hours / 2.).exp());
        let config = ((f.0 >> (74 - 53)) & 7) as usize;
        let tune = |m: &mut Knock, hz: f64, life: f64| {
            let n = Knock::new(self.dt, hz, life);
            m.g = n.g;
            m.drag = n.drag;
        };
        let table: &[[f32; 4]] = if self.extended {
            &super::plate::BRIDGE
        } else {
            &MODES[config]
        };
        for (i, [hz, b, m, h]) in table.iter().copied().enumerate() {
            let loss = if f.on(74) {
                0.013 + 0.000012 * f64::from(hz)
            } else {
                0.014
            };
            let pole = Knock::new(self.dt, hz as f64, 1. / (PI * hz as f64 * loss));
            let group = &mut self.panels[i / 4];
            group.spring[i % 4] = pole.g;
            group.drag[i % 4] = pole.drag;
            for (row, value) in group.basis.iter_mut().zip([b, m, h]) {
                row[i % 4] = value;
            }
        }
        let c = 331.3 + 0.606 * temp + 0.0124 * rh;
        let h = self.lid as f64;
        let freq = [
            315.,
            762.,
            212.,
            118.,
            547.,
            987.,
            62.,
            c / 3.1,
            c / (1.7 + 0.36 * h),
            1830.,
            2840.,
            c / (2. * self.width as f64),
        ];
        for (i, m) in self.res.iter_mut().enumerate() {
            tune(
                m,
                freq[i],
                [
                    0.22, 0.13, 0.08, 0.17, 0.052, 0.048, 0.19, 0.054, 0.037, 0.011, 0.005, 0.23,
                ][i],
            );
        }
        self.air = (1. - (-2. * PI * 1900. * self.dt).exp()) as f32;
    }
    pub fn clear(&mut self) {
        for group in &mut self.panels {
            group.x = [0.; 4];
            group.v = [0.; 4];
        }
        for m in &mut self.res {
            m.clear();
        }
        self.filter = [0.; 3];
        self.last = 0.;
        self.back = 0.;
        self.tail = 0.;
        self.gliss = 0.;
        self.last_note = None;
    }
    fn excite(&mut self, i: usize, drive: f32) -> f32 {
        let m = &mut self.res[i];
        m.v += (1. - m.drag) * drive;
        m.sample()
    }
    pub fn output(&mut self, y: &mut [f32; 3], mut src: [f32; 3], edge: f32, gradient: f32) {
        let f = self.flags;
        let [l, m, h] = src;
        let sum = l + m + h;
        if f.on(77) {
            src[0] += 0.15 * m;
            src[1] += 0.15 * l - 0.04 * h;
        }
        let mut board = [0.; 3];
        if f.on(73) {
            let count = if self.extended { 64 } else { self.count };
            #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
            let start = {
                let n = count / 4 * 4;
                for group in &mut self.panels[..n / 4] {
                    group.quartet(src, &mut board);
                }
                n
            };
            #[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
            let start = 0;
            for i in start..count {
                self.panels[i / 4].scalar(i % 4, src, &mut board);
            }
        }
        let mut body = 0.;
        if f.on(78) {
            body += 0.41 * self.excite(0, l - m) + 0.29 * self.excite(1, h - m);
        }
        if f.on(79) {
            body += 0.43 * self.excite(2, sum + body);
        }
        if f.on(80) {
            body += (0.31 - 0.14 * self.lid) * self.excite(3, sum);
        }
        if f.on(81) {
            body += 0.18 * self.excite(4, edge + m) + 0.16 * self.excite(5, edge + h);
        }
        if f.on(82) {
            body += 0.38 * self.excite(6, l + body);
        }
        if f.on(87) {
            body += 0.31 * self.excite(7, sum) + 0.23 * self.excite(8, m + h);
        }
        let sum_board = board.iter().sum::<f32>();
        if f.on(83) {
            y[0] += 0.38 * board[0];
            y[1] += 0.38 * board[2];
            y[2] += 0.38 * board[1];
        } else {
            y[2] += 0.38 * sum_board;
        }
        #[cfg(feature = "path-probe")]
        {
            self.plate_out = *y;
        }
        if f.on(88) {
            let room = self.excite(11, sum + 0.15 * self.back);
            self.back += self.air * (room * 0.16 - self.back);
            body += 0.26 * room + 0.18 * self.back;
        }
        if f.on(65) {
            body += 0.32 * self.excite(9, edge);
        }
        if f.on(99) {
            body += self.excite(10, self.gliss);
            self.gliss = 0.;
        }
        y[2] += body;
        #[cfg(feature = "path-probe")]
        {
            self.case_out = *y;
        }
        let mut high = [0.; 3];
        for i in 0..3 {
            self.filter[i] += self.air * (y[i] - self.filter[i]);
            high[i] = y[i] - self.filter[i];
        }
        if f.on(84) {
            y[1] += 0.12 * high[2];
            y[2] -= 0.07 * high[1];
        }
        if f.on(85) {
            y[2] -= 0.25 * self.filter[2];
        }
        if f.on(86) {
            y[1] += (self.lid - 0.7) * 0.24 * high[1];
        }
        if f.on(89) {
            y[0] -= 0.084 * high[0];
            y[1] -= 0.046 * high[1];
        }
        if f.on(90) {
            for i in 0..3 {
                y[i] -= self.audience * 0.12 * high[i];
            }
        }
        if f.on(91) {
            y[1] += gradient * (self.last - y[1]);
        }
        self.last = y[1];
        if f.on(92) {
            y[2] += self.floor * 0.088 * self.filter[0];
        }
    }
}

impl Course {
    pub fn short_segment(&mut self, factor: f32) {
        self.gain[3] *= factor;
    }
}
