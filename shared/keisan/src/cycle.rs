//! 弓・息・ふいごで鳴らし続ける音。1 周期の波を、強さ LEVELS 段で先に計算しておく
use crate::body::{Ear, Even, db};
use crate::set::{Cycle, Source};
use grand_engine::conv::Fft;
use std::f32::consts::TAU;
use std::f64::consts::{PI, TAU as TURN};

const LEVELS: usize = 8;
const SIZE: usize = 1024;
const MID: f64 = 0.7; // 大きさをそろえる強さ
type C = [f64; 2];

fn times(a: C, b: C) -> C {
    [a[0] * b[0] - a[1] * b[1], a[0] * b[1] + a[1] * b[0]]
}
/// 低い音ほど外に出にくい。open より上は、ほぼそのまま出る
fn leave(hz: f64, open: f64) -> C {
    let x = hz / open;
    let d = 1.0 + x * x;
    [x * x / d, x / d]
}

/// 1 周期の波を、倍音に分ける
fn split(wave: &[f64], fft: &Fft, count: usize) -> Vec<C> {
    let mut re: Vec<f32> = wave.iter().map(|&x| x as f32).collect();
    let mut im = vec![0.0f32; SIZE];
    fft.run(&mut re, &mut im);
    let k = 2.0 / SIZE as f64;
    (1..=count)
        .map(|n| [f64::from(re[n]) * k, -f64::from(im[n]) * k])
        .collect()
}

/// 音を出すところの波の倍音。返すのは cos と sin の係数
fn source(s: &Source, hz: f64, key: f64, e: f64, count: usize, fft: &Fft) -> Vec<C> {
    let each = |f: &dyn Fn(f64, f64) -> C| -> Vec<C> {
        (1..=count).map(|n| f(n as f64, n as f64 * hz)).collect()
    };
    let turn = |i: usize| TURN * i as f64 / SIZE as f64;
    match *s {
        Source::Bow { point } => each(&|n, _| {
            // 弦は弓に引かれて滑り、駒を押す力はのこぎり波になる。弓の位置が節になる倍音は弱い
            let node = 1.0 - 0.35 * (PI * n * point).cos().powi(8);
            [0.0, node / n]
        }),
        Source::Cone { lost, open } => {
            // 切り取られた先端の分だけ、リードが閉じている時間がある
            let shut = (2.0 * lost * hz / 343.0).clamp(0.02, 0.5);
            each(&|n, f| {
                let inside = (PI * n * shut).sin() / (n * PI * shut);
                let leak = 1.0 / (1.0 + (f / (1.6 * open)).powi(2)).sqrt();
                times([inside * n * shut.sqrt() / n.max(1.0), 0.0], leave(f, open))
                    .map(|x| x * leak)
            })
        }
        Source::Tube { open, over } => each(&|n, f| {
            // 閉じた管は奇数の倍音で鳴る。音孔より高い音では、その区別がなくなる
            let upper = ((key - f64::from(over)) / 3.0).clamp(0.0, 1.0);
            let even = (0.03 + 0.25 * upper + 0.7 * (f / (1.5 * open)).powi(2)).min(0.9);
            let odd = n as usize % 2 == 1;
            let size = if odd { 1.0 } else { even } / n;
            let leak = 1.0 / (1.0 + (f / (1.8 * open)).powi(2)).sqrt();
            let sign = if (n as usize / 2).is_multiple_of(2) {
                1.0
            } else {
                -1.0
            };
            times([size * sign, 0.0], leave(f, open)).map(|x| x * leak)
        }),
        Source::Lip { bell, steep, cup } => {
            // 唇のすき間を通る空気。強く吹くほど、短い山になる
            let sharp = 0.5 + 3.2 * e.powf(1.5);
            let push: Vec<f64> = (0..SIZE)
                .map(|i| (sharp * (turn(i).cos() - 1.0)).exp())
                .collect();
            // 圧力の高いところほど速く進み、波の前が立つ
            let rise = push
                .iter()
                .zip(push.iter().cycle().skip(1))
                .map(|(a, b)| (b - a) * SIZE as f64 / TURN)
                .fold(0.0, f64::max);
            let shift = 0.96 * (steep * (0.1 + e * e)).min(1.0) / rise;
            let mut wave = vec![0.0; SIZE];
            let mut at = 0;
            let place = |j: usize| turn(j) - shift * push[j % SIZE];
            for (i, wave) in wave.iter_mut().enumerate() {
                let t = turn(i);
                while place(at + 1) < t {
                    at += 1;
                }
                let (a, b) = (place(at), place(at + 1));
                let u = ((t - a) / (b - a)).clamp(0.0, 1.0);
                *wave = push[at % SIZE] * (1.0 - u) + push[(at + 1) % SIZE] * u;
            }
            split(&wave, fft, count)
                .into_iter()
                .enumerate()
                .map(|(i, x)| {
                    let f = hz * (i + 1) as f64;
                    let r = f / cup;
                    let mouth = 0.55 + 0.75 / (1.0 + (1.6 * (r - 1.0 / r)).powi(2));
                    times(x, leave(f, bell)).map(|x| x * mouth)
                })
                .collect()
        }
        Source::Jet { push, skew, open } => {
            let k = push * (0.55 + 0.75 * e);
            let wave: Vec<f64> = (0..SIZE)
                .map(|i| (k * turn(i).sin() + skew).tanh())
                .collect();
            split(&wave, fft, count)
                .into_iter()
                .enumerate()
                .map(|(i, x)| {
                    let f = hz * (i + 1) as f64;
                    let leak = 1.0 / (1.0 + (f / open).powi(2));
                    times(x, leave(f, 900.0)).map(|x| x * leak)
                })
                .collect()
        }
        Source::Tongue { gap, box_hz } => {
            let swing = 0.7 + 0.6 * e;
            let wave: Vec<f64> = (0..SIZE)
                .map(|i| {
                    // 舌が枠を抜けると開き、枠の中では閉じる
                    let x = swing * turn(i).sin();
                    let area = (x - gap).max(0.0) + 0.55 * (-x - gap * 1.6).max(0.0);
                    (area + 0.02).min(0.85)
                })
                .collect();
            split(&wave, fft, count)
                .into_iter()
                .enumerate()
                .map(|(i, x)| {
                    let n = (i + 1) as f64;
                    let r = n * hz / box_hz;
                    let near = 0.5 + 0.9 / (1.0 + (1.2 * (r - 1.0 / r)).powi(2));
                    [-x[1] * n * near, x[0] * n * near]
                })
                .collect()
        }
    }
}

#[derive(Clone, Copy, Default)]
struct Filter {
    low: f32,
    band: f32,
}
impl Filter {
    fn band(&mut self, x: f32, w: f32, q: f32) -> f32 {
        let a = 1.0 / (1.0 + w * (w + q));
        let high = (x - self.low - (q + w) * self.band) * a;
        let band = self.band + w * high;
        let low = self.low + w * band;
        (self.band, self.low) = (band + w * high, low + w * band);
        band * q
    }
}

#[derive(Clone)]
pub struct Voice {
    phase: [f32; 6],
    e: f32,
    goal: f32,
    gate: f32,
    age: f32,
    swing: f32,
    wander: [f32; 3],
    hiss: Filter,
    burst: f32,
    dice: u32,
    last: f32,
    even: f32, // いま掛けている音量の倍率
    pub on: bool,
    pub held: bool,
}

/// 演奏中に変えられるもの
#[derive(Clone, Copy)]
pub struct Bend {
    pub high: f32, // 半音
    pub vibrato: f32,
}

pub struct Bank {
    set: Cycle,
    rate: f32,
    low: usize,       // tables の先頭の鍵
    tables: Vec<f32>, // [鍵][強さ][SIZE + 3]
    voices: Vec<Voice>,
    seeds: Vec<u32>,
    first: usize,
    hiss: f32,
    lifts: Vec<(f32, Even)>, // 鍵の音量をそろえる倍率と、音程を曲げたときの倍率
    base: f32,
}
const ROW: usize = SIZE + 3;

impl Bank {
    pub fn new(set: &Cycle, keys: (u8, u8), base: u8, ear: &Ear, seed: u64, rate: f64) -> Bank {
        let reach =
            |f: fn(f64, f64) -> f64, start: f64| set.ranks.iter().map(|r| r.0).fold(start, f);
        let low = (f64::from(keys.0) + reach(f64::min, 0.0)).floor() as usize;
        let high = (f64::from(keys.1) + reach(f64::max, 0.0)).ceil() as usize + 1;
        let fft = Fft::new(SIZE);
        let ear = &ear.facing(0.5, rate);
        let mut tables = Vec::with_capacity((high - low + 1) * LEVELS * ROW);
        let mut heard = Vec::with_capacity(high - low + 1); // 表ごとの、倍音の強さと、ならした見積もり
        let part = |key: f64, e: f64| -> Vec<C> {
            let hz = 440.0 * ((key - 69.0) / 12.0).exp2();
            let count = (((0.43 * rate).min(15_000.0) / hz) as usize).clamp(1, SIZE / 3);
            let wide = set.bright.0 * (set.bright.1 / set.bright.0).powf(e);
            let mut parts = source(&set.source, hz, key, e, count, &fft);
            let mut power = 0.0;
            for (i, p) in parts.iter_mut().enumerate() {
                let fall = (-(hz * i as f64) / wide).exp();
                *p = p.map(|x| x * fall);
                power += p[0] * p[0] + p[1] * p[1];
            }
            // 波の大きさをそろえてから、強さに合わせる
            let size = db(set.range * (e - 1.0)) / power.sqrt().max(1.0e-12);
            parts.iter_mut().for_each(|p| *p = p.map(|x| x * size));
            parts
        };
        // 倍音の強さの列を、高さ hz で鳴らしたときに耳へ届く強さの 2 乗
        let arrive = |parts: &[f64], hz: f64, ear_at: fn(&Ear, f64) -> f64| -> f64 {
            let one = |(i, p): (usize, &f64)| p * ear_at(ear, hz * (i + 1) as f64).powi(2);
            parts.iter().enumerate().map(one).sum::<f64>().max(1.0e-18)
        };
        for key in low..=high {
            let power: Vec<f64> = part(key as f64, MID)
                .iter()
                .map(|p| p[0] * p[0] + p[1] * p[1])
                .collect();
            let hz = 440.0 * ((key as f64 - 69.0) / 12.0).exp2();
            let wide = arrive(&power, hz, Ear::at);
            let level = 1.0 / wide.sqrt();
            heard.push((power, hz, wide));
            for l in 0..LEVELS {
                let parts = part(key as f64, l as f64 / (LEVELS - 1) as f64);
                let (mut re, mut im) = (vec![0.0f32; SIZE], vec![0.0f32; SIZE]);
                for (i, p) in parts.iter().enumerate() {
                    // 実部だけ使うので、片側だけ入れればよい
                    re[i + 1] = (p[0] * level) as f32;
                    im[i + 1] = (p[1] * level) as f32;
                }
                fft.run(&mut re, &mut im);
                tables.push(re[SIZE - 1]);
                tables.extend(&re);
                tables.extend([re[0], re[1]]);
            }
        }
        let first = usize::from(keys.0);
        let seeds: Vec<u32> = (first..=usize::from(keys.1))
            .map(|key| (seed as u32).wrapping_mul(2_654_435_761) ^ (key as u32 * 7919 + 1))
            .collect();
        let lifts = (first..=usize::from(keys.1))
            .map(|key| {
                let ranks = &set.ranks[..set.ranks.len().min(6)];
                let all: f64 = ranks.iter().map(|r| r.1 * r.1).sum();
                let loud = |ratio: f64| {
                    let one = |&(tune, strong): &(f64, f64)| {
                        let at = ((key as f64 + tune).round() as usize).saturating_sub(low);
                        let (power, hz, wide) = &heard[at];
                        strong * strong * arrive(power, hz * ratio, Ear::exact) / wide
                    };
                    (ranks.iter().map(one).sum::<f64>() / all)
                        .sqrt()
                        .max(1.0e-9)
                };
                ((1.0 / loud(1.0)) as f32, Even::new(loud))
            })
            .collect();
        let voices = seeds.iter().map(|&seed| Voice::new(seed)).collect();
        Bank {
            set: Cycle {
                vibrato: set.shake(),
                ..*set
            },
            rate: rate as f32,
            low,
            tables,
            voices,
            seeds,
            first,
            hiss: (1.0 / ear.at(set.noise.hz).max(1.0e-3) * (rate / 48_000.0).sqrt()) as f32,
            lifts,
            base: f32::from(base),
        }
    }
    pub fn on(&mut self, key: usize, force: f32) {
        let Some(v) = key
            .checked_sub(self.first)
            .and_then(|i| self.voices.get_mut(i))
        else {
            return;
        };
        v.goal = (0.18 + 0.82 * force).min(1.0);
        v.e = if v.on { v.e } else { v.goal * 0.45 };
        v.age = 0.0;
        v.burst = v.goal;
        if !v.on {
            v.gate = 0.0;
        }
        (v.on, v.held) = (true, true);
    }
    pub fn off(&mut self, key: usize) {
        if let Some(v) = key
            .checked_sub(self.first)
            .and_then(|i| self.voices.get_mut(i))
        {
            v.held = false;
        }
    }
    /// 位相と雑音の並びも含めて、最初の状態に戻す
    pub fn reset(&mut self) {
        for (v, &seed) in self.voices.iter_mut().zip(&self.seeds) {
            *v = Voice::new(seed);
        }
    }
    pub fn stop(&mut self, key: usize) {
        if let Some(v) = key
            .checked_sub(self.first)
            .and_then(|i| self.voices.get_mut(i))
        {
            *v = Voice {
                dice: v.dice,
                ..Voice::new(v.dice)
            };
        }
    }
    pub fn busy(&self) -> bool {
        self.voices.iter().any(|v| v.on)
    }
    /// 512 サンプルごとに呼ぶ
    pub fn check(&mut self) {
        for v in self
            .voices
            .iter_mut()
            .filter(|v| v.on && !v.held && v.gate < 1.0e-5)
        {
            *v = Voice::new(v.dice);
        }
    }
    pub fn next(&mut self, n: usize, bend: Bend, out: &mut [[f32; 32]; 3]) {
        let set = &self.set;
        let ms = 0.001 * self.rate;
        for (i, v) in self.voices.iter_mut().enumerate().filter(|(_, v)| v.on) {
            let key = self.first + i;
            let hz = 440.0 * ((key as f32 - 69.0) / 12.0).exp2();
            let (lift, even) = &self.lifts[i];
            let goal = lift * even.at(bend.high);
            // 低い音ほど、立ち上がりに時間がかかる
            let slow = ((self.base - key as f32) / 24.0).exp2().clamp(0.5, 2.5);
            let soft = 1.0 - v.goal;
            let attack =
                (set.attack.1 as f32 + (set.attack.0 - set.attack.1) as f32 * soft) * slow * ms;
            let (up, down) = (
                1.0 - (-2.6 / attack).exp(),
                1.0 - (-3.0 / (set.release as f32 * slow.sqrt() * ms)).exp(),
            );
            let lift = 1.0 - (-1.6 / attack).exp();
            let burst = (-1.0 / (set.noise.ms as f32 * ms)).exp();
            let turn = set.vibrato.0 as f32 / self.rate;
            let wander = 1.0 - (-TAU * 3.0 / self.rate).exp();
            let kick = (self.rate / 48_000.0).sqrt();
            let w = (PI as f32 * set.noise.hz as f32 / self.rate).min(1.2);
            for i in 0..n {
                let noise = v.noise();
                v.age += 1.0;
                v.gate += if v.held {
                    up * (1.0 - v.gate)
                } else {
                    down * (0.0 - v.gate)
                };
                v.e += lift * (v.goal - v.e);
                v.burst *= burst;
                // ゆっくりしたゆらぎ。人が息や弓を完全には一定にできない分
                let r = v.noise() * kick * 9.0;
                v.wander[0] += wander * (r - v.wander[0]);
                v.wander[1] += wander * (v.wander[0] - v.wander[1]);
                v.swing += turn * (1.0 + 0.06 * v.wander[1]);
                v.swing -= v.swing.floor();
                let ready = ((v.age / ms - 220.0) / 420.0).clamp(0.0, 1.0);
                let shake = (TAU * v.swing).sin() * bend.vibrato * ready;
                let start = (-v.age / (0.6 * attack + 8.0 * ms)).exp();
                let cents = set.vibrato.1 as f32 * shake
                    + set.drift as f32 * v.wander[1]
                    + set.scoop as f32 * start
                    + set.noise.chiff as f32 * 14.0 * v.wander[0] * start;
                let step = hz / self.rate * ((bend.high + cents * 0.01) / 12.0).exp2();
                let e = (v.e * (1.0 + 0.045 * v.wander[1])
                    + set.vibrato.2 as f32 * 0.16 * shake * v.e)
                    .clamp(0.0, 1.0)
                    * (LEVELS - 1) as f32;
                let level = (e as usize).min(LEVELS - 2);
                let mix = e - level as f32;
                let mut y = 0.0;
                for (r, &(tune, strong)) in set.ranks.iter().enumerate().take(6) {
                    let at = ((key as f64 + tune).round() as usize).saturating_sub(self.low);
                    let table = &self.tables[(at * LEVELS + level) * ROW..][..ROW * 2];
                    v.phase[r] += step * semitones(tune);
                    v.phase[r] -= v.phase[r].floor();
                    let t = v.phase[r] * SIZE as f32;
                    let j = (t as usize).min(SIZE - 1);
                    let u = t - j as f32;
                    let read = |row: &[f32]| {
                        let [a, b, c, d] = [row[j], row[j + 1], row[j + 2], row[j + 3]];
                        let p = 0.5 * (c - a);
                        let q = a - 2.5 * b + 2.0 * c - 0.5 * d;
                        let r = 0.5 * (d - a) + 1.5 * (b - c);
                        ((r * u + q) * u + p) * u + b
                    };
                    let (lo, hi) = table.split_at(ROW);
                    y += strong as f32 * (read(lo) * (1.0 - mix) + read(hi) * mix);
                }
                v.last = y;
                let hiss = v.hiss.band(noise, w, 1.2) * self.hiss;
                let amount = set.noise.gain as f32
                    * v.e
                    * (1.0 + set.noise.pulse as f32 * y.clamp(-1.0, 1.0));
                let burst = set.noise.chiff as f32 * v.burst * v.burst;
                let even = Even::follow(&mut v.even, goal, self.rate);
                out[0][i] += even * (y * v.gate + hiss * (amount * v.gate + burst));
            }
        }
    }
}

fn semitones(tune: f64) -> f32 {
    ((tune / 12.0).exp2()) as f32
}
impl Voice {
    fn new(dice: u32) -> Voice {
        let mut v = Voice {
            phase: [0.0; 6],
            e: 0.0,
            goal: 0.0,
            gate: 0.0,
            age: 0.0,
            swing: 0.0,
            wander: [0.0; 3],
            hiss: Filter::default(),
            burst: 0.0,
            dice,
            last: 0.0,
            even: 0.0,
            on: false,
            held: false,
        };
        for i in 0..6 {
            v.phase[i] = v.noise() * 0.5 + 0.5;
        }
        v
    }
    fn noise(&mut self) -> f32 {
        self.dice = self
            .dice
            .wrapping_mul(1_664_525)
            .wrapping_add(1_013_904_223);
        self.dice as i32 as f32 / 2_147_483_648.0
    }
}
