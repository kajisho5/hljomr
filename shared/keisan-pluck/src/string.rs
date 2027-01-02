//! 1 本の弦の振動を 1 つずつ進める
use std::f64::consts::{PI, TAU};
pub const LANES: usize = 8;
pub type Lane = [f32; LANES];
#[inline(always)]
pub fn each(f: impl Fn(usize) -> f32) -> Lane {
    std::array::from_fn(f)
}
const STILL: f32 = 4.0e-7;
pub const FAINT: f32 = 1.0e-22;

#[derive(Clone, Default)]
struct Group {
    turn: [Lane; 2],
    base: [Lane; 2], // 余韻の長さを変える前の turn
    loss: Lane,      // 1 サンプルの減り方
    angle: Lane,
    now: [Lane; 2],
    pluck: Lane,
    shake: Lane,
    pull: Lane,
    slope: Lane,
    buzz: Lane, // さわりの位置での振幅
    back: Lane, // さわりの力 1 N が足す量
    still: bool,
}
pub struct Span<'a> {
    pub hz: f64,
    pub length: f64,
    pub tension: f64,
    pub ei: f64,       // 曲げ硬さ N m²
    pub thick: f64,    // 太さ m
    pub eta: [f64; 3], // 減り方：一定、1 kHz ごと、曲げ
    pub point: f64,    // はじく位置 m。駒から
    pub width: f64,
    pub touch: f64, // さわりの位置 m。駒から
    pub gap: f32,   // さわりまでのすき間 m。0 なら、さわりなし
    pub most: usize,
    pub couple: f64, // 横揺れの伝わり方。1 kHz での倍率。0 なら縦揺れ
    pub drain: &'a dyn Fn(f64) -> f64,
}
#[derive(Clone, Default)]
pub struct Line {
    groups: Vec<Group>,
    pub alive: bool,
    wall: f32,
    pub gap: f32,
    hard: f32,        // さわりの面の硬さ N/m
    pub slowest: f64, // いちばん長く残る倍音の減り方 1/s
}
fn air(hz: f64, thick: f64, rho: f64) -> f64 {
    let m = thick / 4.0 * (TAU * hz / 1.5e-5).sqrt();
    PI * hz * 1.2 / rho * (2.0 * 2.0f64.sqrt() * m + 1.0) / (m * m)
}
impl Line {
    pub fn new(s: &Span, rate: f64) -> Line {
        let mass = s.tension / (2.0 * s.length * s.hz).powi(2); // kg/m
        let rho = mass / (PI / 4.0 * s.thick * s.thick);
        let b = PI * PI * s.ei / (s.tension * s.length * s.length);
        let rows: Vec<_> = (1..=s.most)
            .map(|n| n as f64)
            .map(|k| (k, s.hz * k * ((1.0 + b * k * k) / (1.0 + b)).sqrt()))
            .take_while(|r| r.1 < (0.42 * rate).min(15_000.0))
            .collect();
        let mut ease = 0.0; // さわりの力 1 N が、次のサンプルまでにさわりの位置を動かす量
        let mut slowest = f64::MAX;
        let groups = rows
            .chunks(LANES)
            .map(|chunk| {
                let mut g = Group::default();
                for (i, &(k, hz)) in chunk.iter().enumerate() {
                    let w = TAU * hz;
                    let couple = if s.couple == 0.0 {
                        1.0
                    } else {
                        let x = hz / 1000.0;
                        s.couple * x / (1.0 + x * x).sqrt()
                    };
                    let loss = air(hz, s.thick, rho)
                        + PI * hz * (s.eta[0] + s.eta[1] * hz / 1000.0 + s.eta[2] * b * k * k)
                        + s.tension / s.length * (s.drain)(hz) * couple * couple;
                    let fade = (-loss / rate).exp();
                    g.turn[0][i] = ((w / rate).cos() * fade) as f32;
                    g.turn[1][i] = ((w / rate).sin() * fade) as f32;
                    g.loss[i] = (loss / rate) as f32;
                    slowest = slowest.min(loss);
                    g.angle[i] = (w / rate) as f32;
                    let wide = PI * k * s.width / (2.0 * s.length);
                    let at = |x: f64| (PI * k * x / s.length).sin();
                    let unit = 2.0 / (mass * s.length * w * rate);
                    g.pluck[i] = (unit * at(s.point) * wide.sin() / wide.max(1e-9)) as f32;
                    g.shake[i] = (2.0 / (PI * k * w) * couple) as f32;
                    g.pull[i] = (s.tension * k * PI / s.length * couple) as f32;
                    g.slope[i] = (k * PI / s.length) as f32;
                    g.buzz[i] = at(s.touch) as f32;
                    g.back[i] = (unit * at(s.touch)) as f32;
                    ease += unit * at(s.touch).powi(2) * (w / rate).sin();
                }
                g.base = g.turn;
                g
            })
            .collect();
        Line {
            groups,
            slowest,
            alive: false,
            wall: 0.0,
            gap: s.gap,
            // 1 サンプルの間に押し返しすぎると発振するので、間隔が長いときは面を軟らかくする
            hard: 1.5e4f64.min(0.5 / ease.max(1.0e-12)) as f32,
        }
    }
    pub fn stop(&mut self) {
        for g in &mut self.groups {
            g.now = Default::default();
            g.still = true;
        }
        (self.alive, self.wall) = (false, 0.0);
    }
    /// 余韻の長さを変える。more は減り方に足す割合（0 で元のまま、1 で 2 倍速く減る）
    pub fn ring(&mut self, more: f32) {
        for g in &mut self.groups {
            let fade = each(|i| (-g.loss[i] * more).exp());
            g.turn = [0, 1].map(|c| each(|i| g.base[c][i] * fade[i]));
        }
    }
    pub fn wake(&mut self) {
        self.groups.iter_mut().for_each(|g| g.still = false);
        self.alive = true;
    }
    pub fn check(&mut self) {
        for g in self.groups.iter_mut().filter(|g| !g.still) {
            if (0..LANES).all(|i| (g.now[0][i].abs() + g.now[1][i].abs()) * g.slope[i] < STILL) {
                g.now = Default::default();
                g.still = true;
            }
        }
        self.alive = self.groups.iter().any(|g| !g.still);
    }
    /// 返すのは、駒を押す力 N と、傾きの 2 乗の和
    pub fn next(&mut self, pluck: f32, shake: f32, bend: f32, keep: f32) -> (f32, f32) {
        let (mut force, mut steep, mut high) = ([0.0f32; LANES], [0.0f32; LANES], [0.0f32; LANES]);
        let (wall, gap) = (self.wall, self.gap);
        for g in self.groups.iter_mut().filter(|g| !g.still) {
            let [mut c, mut s] = g.turn;
            if bend != 0.0 || keep != 1.0 {
                let a = each(|i| g.angle[i] * bend);
                let b = each(|i| a[i] * a[i]);
                let ds = each(|i| a[i] - a[i] * b[i] / 6.0);
                let dc = each(|i| 1.0 - b[i] / 2.0 + b[i] * b[i] / 24.0);
                (c, s) = (
                    each(|i| (c[i] * dc[i] - s[i] * ds[i]) * keep),
                    each(|i| (s[i] * dc[i] + c[i] * ds[i]) * keep),
                );
            }
            let x = g.now[0];
            let w = each(|i| {
                g.now[1][i] + pluck * g.pluck[i] + shake * g.shake[i] + wall * g.back[i] + FAINT
            });
            let q = each(|i| x[i] * c[i] + w[i] * s[i]);
            g.now = [q, each(|i| w[i] * c[i] - x[i] * s[i])];
            force = each(|i| force[i] + q[i] * g.pull[i]);
            let t = each(|i| q[i] * g.slope[i]);
            steep = each(|i| steep[i] + t[i] * t[i]);
            if gap > 0.0 {
                high = each(|i| high[i] + q[i] * g.buzz[i]);
            }
        }
        if gap > 0.0 {
            // 下の面に当たったときだけ押し返す
            let in_ = -high.iter().sum::<f32>() - gap;
            self.wall = in_.max(0.0) * self.hard;
        }
        (
            force.iter().sum::<f32>() + self.wall * 0.5,
            steep.iter().sum(),
        )
    }
}
