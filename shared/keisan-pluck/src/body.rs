//! 胴。低い共鳴は 1 つずつ、高い共鳴は「板の平均の動きやすさ」から並べる
use crate::string::{FAINT, LANES, Lane, each};
use grand_engine::keys::chance;
use std::f64::consts::{PI, TAU};
#[derive(Clone, Copy)]
pub struct Wood {
    pub low: &'static [(f64, f64, f64, f64)], // Hz、Q、駒から見た重さ kg、音の出やすさ
    pub from: f64,                            // ここから上は統計で並べる Hz
    pub gap: f64,                             // 共鳴の間隔 Hz
    pub soft: f64,                            // 平均の動きやすさ m/s/N
    pub loss: (f64, f64),                     // 減り方 η。一定、1 kHz ごと
    pub clear: f64,                           // これより上の音は板から外に出やすい Hz
    pub lift: f64,                            // その強まり方
    pub foot: f64,                            // 駒の重さ kg
    pub place: u64,
}
struct Mode {
    hz: f64,
    loss: f64,
    size: f64,
    wave: f64,
    turn: f64,
    out: [f64; 2],
}
pub struct Shape(Vec<Mode>);
impl Shape {
    pub fn new(w: &Wood, rate: f64) -> Shape {
        let mut all: Vec<Mode> = w
            .low
            .iter()
            .map(|&(hz, q, mass, loud)| Mode {
                hz,
                loss: PI * hz / q,
                size: 1.0 / mass.sqrt() / 1.41,
                wave: 0.0,
                turn: 0.0,
                out: [loud * (0.1 / mass).sqrt(); 2],
            })
            .collect();
        let (mut hz, mut k) = (w.from, 0u64);
        while hz < 14_000f64.min(0.45 * rate) {
            let gap = w.gap * (hz / 2000.0).max(1.0);
            let r = |j: u64| chance(w.place * 1000 + k * 8 + j);
            let eta = (w.loss.0 + w.loss.1 * hz / 1000.0) * (0.75 + 0.5 * r(0));
            let heavy = 1.0 / (1.0 + (TAU * hz * w.foot * w.soft).powi(2)).sqrt();
            let x = hz / w.clear;
            let over = x * x / (1.0 + x * x);
            let loud = over.powf(0.25) * (1.0 + w.lift * over);
            let apart = (hz / 900.0).min(1.0) * 0.5 * PI * (r(1) - 0.5);
            let at = TAU * r(2);
            let low = (1.0 - hz / 500.0).max(0.0);
            let out =
                [-1.0, 1.0].map(|e| loud * (1.41 * (at + e * apart).cos() * (1.0 - low) + low));
            all.push(Mode {
                hz,
                loss: PI * hz * eta,
                size: (4.0 * gap * w.soft).sqrt() * heavy,
                wave: PI * (1.0 + (hz / 60.0).sqrt() * (0.5 + r(3))) / 1.0,
                turn: TAU * r(4),
                out,
            });
            hz += gap * (0.4 + 1.2 * r(5));
            k += 1;
        }
        Shape(all)
    }
    fn reach(m: &Mode, x: f64) -> f64 {
        m.size * 1.41 * (m.wave * x + m.turn).cos()
    }
    pub fn drain(&self, x: f64, hz: f64) -> f64 {
        let w = TAU * hz;
        self.0
            .iter()
            .map(|m| {
                let (w0, d) = (TAU * m.hz, 2.0 * m.loss);
                Shape::reach(m, x).powi(2) * d * w * w
                    / ((w0 * w0 - w * w).powi(2) + (d * w).powi(2))
            })
            .sum()
    }
    pub fn weights(&self, x: f64, top: f64) -> Vec<Lane> {
        let n = self.0.iter().filter(|m| m.hz < top).count();
        self.0[..n]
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
pub struct Body {
    turn: Vec<[Lane; 2]>,
    out: Vec<[Lane; 2]>,
    now: Vec<[Lane; 2]>,
    push: Vec<Lane>,
    step: f32,
}
impl Body {
    pub fn new(s: &Shape, rate: f64) -> Body {
        let part = |f: &dyn Fn(&Mode) -> f64| -> Vec<Lane> {
            s.0.chunks(LANES)
                .map(|c| {
                    let mut x = [0.0; LANES];
                    for (x, m) in x.iter_mut().zip(c) {
                        *x = f(m) as f32;
                    }
                    x
                })
                .collect()
        };
        let two = |a: Vec<Lane>, b: Vec<Lane>| -> Vec<[Lane; 2]> {
            a.into_iter().zip(b).map(|(a, b)| [a, b]).collect()
        };
        let fade = |m: &Mode| (-m.loss / rate).exp();
        let turn = two(
            part(&|m| (TAU * m.hz / rate).cos() * fade(m)),
            part(&|m| (TAU * m.hz / rate).sin() * fade(m)),
        );
        let n = turn.len();
        Body {
            turn,
            out: two(part(&|m| m.out[0]), part(&|m| m.out[1])),
            now: vec![Default::default(); n],
            push: vec![Default::default(); n],
            step: (1.0 / rate) as f32,
        }
    }
    pub fn stop(&mut self) {
        self.now.fill(Default::default());
        self.push.fill([0.0; LANES]);
    }
    pub fn push(&mut self, weights: &[Lane], force: f32) {
        for (p, w) in self
            .push
            .as_flattened_mut()
            .iter_mut()
            .zip(weights.as_flattened())
        {
            *p += w * force;
        }
    }
    pub fn moving(&self, weights: &[Lane]) -> f32 {
        let mut sum = [0.0f32; LANES];
        for (n, w) in self.now.iter().zip(weights) {
            sum = each(|i| sum[i] + w[i] * n[0][i]);
        }
        sum.iter().sum()
    }
    pub fn next(&mut self) -> [f32; 2] {
        let mut sum = [[0.0f32; LANES]; 2];
        for ((now, turn), (out, push)) in self
            .now
            .iter_mut()
            .zip(&self.turn)
            .zip(self.out.iter().zip(&mut self.push))
        {
            let [c, s] = *turn;
            let x = now[1];
            let v = each(|i| now[0][i] + push[i] * self.step + FAINT);
            let fast = each(|i| v[i] * c[i] - x[i] * s[i]);
            *now = [fast, each(|i| v[i] * s[i] + x[i] * c[i])];
            sum[0] = each(|i| sum[0][i] + fast[i] * out[0][i]);
            sum[1] = each(|i| sum[1][i] + fast[i] * out[1][i]);
            *push = [0.0; LANES];
        }
        sum.map(|s| s.iter().sum())
    }
}
