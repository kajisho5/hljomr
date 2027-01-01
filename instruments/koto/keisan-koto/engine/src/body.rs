//! 胴。桐の板と中の空気の振動を足し合わせる。柱で受けた力から、柱の速さと、外に出る音を求める
use crate::string::{FAINT, LANES, each};
use grand_engine::keys::chance;
use std::f64::consts::{PI, TAU};

/// 共鳴 Hz。84（中の空気）と 99（表板）は Coaldrake の ICA 2019、128〜475 は同じ著者の COMSOL の
/// ポスター（2012）の計算値。405、451、510 は 2020 年の論文の要旨から。490 は間を埋める設計値
const KNOWN: [f64; 22] = [
    84.0, 99.0, 128.0, 212.0, 219.0, 253.0, 258.0, 290.0, 318.0, 338.0, 347.0, 356.0, 364.0, 382.0,
    397.0, 405.0, 430.0, 451.0, 463.0, 475.0, 490.0, 510.0,
];
/// 板の、点を押したときの動きやすさ m/s/N。厚さ 20 mm、密度 265 kg/m³ の桐から
const SOFT: f64 = 1.7e-3;
/// 振動ごとの節の位置は測定値がない。60 通りのうち、A3 の倍音の強さが実物の図（Coaldrake 2019）に
/// いちばん近いものを選んだ
const PLACE: u64 = 147;
const FOOT: f64 = 0.012; // kg。柱の重さ
const CLEAR: f64 = 1300.0; // Hz。これより低い音は、板から外に出にくい
const MEET: f64 = 1.5; // 1.3 kHz から上で強まる分。設計値
const TOP: f64 = 14_000.0;
const END: f32 = 0.35; // 竜角の動きやすさ。表板との比。設計値

struct Mode {
    hz: f64,
    loss: f64, // 1/s
    size: f64, // 柱 1 つを押したときの効き方
    wave: f64, // 長さ方向の細かさ 1/m
    turn: f64,
    out: [f64; 2],
}
pub struct Shape(Vec<Mode>);

impl Shape {
    pub fn new(rate: f64) -> Shape {
        let mut all: Vec<f64> = KNOWN.to_vec();
        let mut hz = 530.0;
        let mut i = 0;
        while hz < TOP.min(0.45 * rate) {
            all.push(hz);
            // 高い振動は間引き、その分を 1 つずつ強くする。平均の動きやすさは変わらない
            let gap = 30.0 * (hz / 2000.0).max(1.0);
            hz += gap * (0.4 + 1.2 * chance(7000 + i));
            i += 1;
        }
        let modes = (0..all.len())
            .map(|k| {
                let hz = all[k];
                let below = if k > 0 { all[k - 1] } else { 60.0 };
                let above = all.get(k + 1).copied().unwrap_or(hz + 200.0);
                let gap = ((above - below) / 2.0).max(8.0);
                let r = |j: u64| chance(PLACE * 1000 + k as u64 * 8 + j);
                let lossy = 0.022 + 0.012 * r(0) + 0.01 * (hz / 4000.0).min(1.5);
                // 柱の重さで、高い音は胴に伝わりにくい
                let heavy = 1.0 / (1.0 + (TAU * hz * FOOT * SOFT).powi(2)).sqrt();
                let x = hz / CLEAR;
                // 板を伝わる波が空気の波より速くなる 1.3 kHz から上は、音が外に出やすい
                let over = x * x / (1.0 + x * x);
                let mut loud = over.powf(0.25) * (1.0 + MEET * over);
                if hz < 90.0 {
                    loud *= 0.5; // 実物の図の 86 Hz に合わせた
                }
                let apart = (hz / 900.0).min(1.0) * 0.5 * PI * (r(1) - 0.5);
                let at = TAU * r(2);
                let to = |ear: f64| loud * 1.41 * (at + ear * apart).cos() * gap.sqrt();
                // 左右とも打ち消す向きにならないよう、低い音は正面でそろえる
                let low = (1.0 - hz / 500.0).max(0.0);
                let front = loud * gap.sqrt();
                let out = [-1.0, 1.0].map(|e| to(e) * (1.0 - low) + front * low);
                Mode {
                    hz,
                    loss: PI * hz * lossy,
                    size: (4.0 * gap * SOFT).sqrt() * heavy,
                    wave: PI * (1.0 + (hz / 60.0).sqrt() * (0.5 + r(3))) / 1.8,
                    turn: TAU * r(4),
                    out: out.map(|x| x / gap.sqrt()),
                }
            })
            .collect();
        Shape(modes)
    }
    fn reach(mode: &Mode, x: f64) -> f64 {
        mode.size * 1.41 * (mode.wave * x + mode.turn).cos()
    }
    /// 位置 x m の柱での、動きやすさの実部。弦から胴へ逃げる力を決める
    pub fn drain(&self, x: f64, hz: f64) -> f64 {
        let w = TAU * hz;
        self.0
            .iter()
            .map(|m| {
                let a = Shape::reach(m, x).powi(2);
                let (w0, d) = (TAU * m.hz, 2.0 * m.loss);
                a * d * w * w / ((w0 * w0 - w * w).powi(2) + (d * w).powi(2))
            })
            .sum()
    }
    /// 竜角と、それぞれの振動とのつながり。端は厚い木で、表板より動きにくい
    pub fn end(&self) -> Vec<[f32; LANES]> {
        let mut all = self.weights(0.0, f64::MAX);
        all.iter_mut().flatten().for_each(|w| *w *= END);
        all
    }
    /// 位置 x m の柱と、top Hz までの振動とのつながり
    pub fn weights(&self, x: f64, top: f64) -> Vec<[f32; LANES]> {
        let count = self.0.iter().filter(|m| m.hz < top).count();
        self.0[..count]
            .chunks(LANES)
            .map(|c| {
                let mut w = [0.0; LANES];
                for (w, m) in w.iter_mut().zip(c) {
                    *w = Shape::reach(m, x) as f32;
                }
                w
            })
            .collect()
    }
}

/// 動いている胴。力を入れると、すべての振動の速さが進む
pub struct Body {
    turn: Vec<[[f32; LANES]; 2]>,
    out: Vec<[[f32; LANES]; 2]>,
    now: Vec<[[f32; LANES]; 2]>, // 速さ、位置 × 角速度
    push: Vec<[f32; LANES]>,
    step: f32,
}
impl Body {
    pub fn new(shape: &Shape, rate: f64) -> Body {
        let part = |f: &dyn Fn(&Mode) -> f64| -> Vec<[f32; LANES]> {
            shape
                .0
                .chunks(LANES)
                .map(|c| {
                    let mut x = [0.0; LANES];
                    for (x, m) in x.iter_mut().zip(c) {
                        *x = f(m) as f32;
                    }
                    x
                })
                .collect()
        };
        let fade = |m: &Mode| (-m.loss / rate).exp();
        let (c, s) = (
            part(&|m| (TAU * m.hz / rate).cos() * fade(m)),
            part(&|m| (TAU * m.hz / rate).sin() * fade(m)),
        );
        let (l, r) = (part(&|m| m.out[0]), part(&|m| m.out[1]));
        let n = c.len();
        Body {
            turn: c.into_iter().zip(s).map(|(c, s)| [c, s]).collect(),
            out: l.into_iter().zip(r).map(|(l, r)| [l, r]).collect(),
            now: vec![Default::default(); n],
            push: vec![Default::default(); n],
            step: (1.0 / rate) as f32,
        }
    }
    pub fn reset(&mut self) {
        self.now.fill(Default::default());
        self.push.fill(Default::default());
    }
    /// 揺れを keep 倍に弱める
    pub fn fade(&mut self, keep: f32) {
        for x in self.now.iter_mut().flatten().flatten() {
            *x *= keep;
        }
    }
    pub fn push(&mut self, weights: &[[f32; LANES]], force: f32) {
        // 1 列に並べて足すと、まとめて計算される
        let all = self.push.as_flattened_mut().iter_mut();
        for (p, w) in all.zip(weights.as_flattened()) {
            *p += w * force;
        }
    }
    /// 柱の速さ m/s
    pub fn moving(&self, weights: &[[f32; LANES]]) -> f32 {
        let mut sum = [0.0f32; LANES];
        for (n, w) in self.now.iter().zip(weights) {
            for i in 0..LANES {
                sum[i] += w[i] * n[0][i];
            }
        }
        sum.iter().sum()
    }
    /// 1 サンプル進めて、左右に出る音を返す
    pub fn next(&mut self) -> [f32; 2] {
        let mut sum = [[0.0f32; LANES]; 2];
        for ((now, turn), (out, push)) in self
            .now
            .iter_mut()
            .zip(&self.turn)
            .zip(self.out.iter().zip(&mut self.push))
        {
            // 1 段ずつ 8 個まとめて計算する。1 つのループに書くと、まとめて計算されない
            let [c, s] = *turn;
            let x = now[1];
            let v = each(|i| now[0][i] + push[i] * self.step + FAINT);
            let fast = each(|i| v[i] * c[i] - x[i] * s[i]);
            let far = each(|i| v[i] * s[i] + x[i] * c[i]);
            *now = [fast, far];
            sum[0] = each(|i| sum[0][i] + fast[i] * out[0][i]);
            sum[1] = each(|i| sum[1][i] + fast[i] * out[1][i]);
            *push = [0.0; LANES];
        }
        sum.map(|s| s.iter().sum())
    }
}
