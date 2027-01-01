//! 1 本の弦の、片側の区間。両端の間の振動を 1 つずつ進める
use crate::press::DENSITY;
use std::f64::consts::{PI, TAU};

pub const LANES: usize = 8;
type Lane = [f32; LANES];
/// 8 個分をまとめて作る
#[inline(always)]
pub fn each(f: impl Fn(usize) -> f32) -> Lane {
    std::array::from_fn(f)
}

/// これより静かなら止める
const STILL: f32 = 4.0e-7;
/// 消えかけの値が極端に小さくなると計算が遅くなるので、聞こえない値を足し続ける
pub const FAINT: f32 = 1.0e-22;

#[derive(Clone, Default)]
struct Group {
    turn: [Lane; 2],
    base: [Lane; 2], // 余韻の量が標準のときの turn
    loss: Lane,      // 1 サンプルで減る割合（自然対数）
    angle: Lane,
    now: [Lane; 2], // 位置 m、速さ ÷ 角速度 m
    pluck: Lane,    // 爪の力 1 N が、1 サンプルで足す量
    shake: Lane,    // 柱の速さの変化 1 m/s が足す量
    pull: Lane,     // 位置から、柱を押す力 N
    slope: Lane,    // 位置から、傾きの大きさ
    end: Lane,      // 位置から、竜角を引く力 N
    still: bool,    // 静かになったので、計算しない
}
/// 区間の決まり
pub struct Span<'a> {
    pub length: f64,                    // m
    pub tension: f64,                   // N
    pub detune: f64,                    // 高さの比
    pub stiff: f64,                     // 弦の硬さ B
    pub point: f64,                     // 爪の位置 m。柱と反対の端から
    pub width: f64,                     // 爪の幅 m
    pub most: usize,                    // 振動の数の上限
    pub couple: &'a dyn Fn(f64) -> f64, // 胴への伝わり方。周波数ごとの倍率
    pub drain: &'a dyn Fn(f64) -> f64,  // 胴の動きやすさの実部
}
#[derive(Clone, Default)]
pub struct Line {
    groups: Vec<Group>,
    pub alive: bool,
    pub slowest: f64,
}

/// 空気の抵抗で減る速さ 1/s。細い円柱のまわりの粘り気から（Fletcher）
pub fn air(hz: f64) -> f64 {
    let radius = 0.5e-3;
    let m = radius / 2.0 * (TAU * hz / 1.5e-5).sqrt();
    PI * hz * 1.2 / 1380.0 * (2.0 * 2.0f64.sqrt() * m + 1.0) / (m * m)
}
/// より合わせた繊維どうしがこすれて減る速さ 1/s。設計値
fn inside(hz: f64, bend: f64) -> f64 {
    PI * hz * (1.5e-4 + 0.05 * bend)
}

impl Line {
    pub fn new(span: &Span, rate: f64) -> Line {
        let root = (span.tension / DENSITY).sqrt() / (2.0 * span.length) * span.detune;
        let rows: Vec<_> = (1..=span.most)
            .map(|n| {
                let k = n as f64;
                (k, root * k * (1.0 + span.stiff * k * k).sqrt())
            })
            .take_while(|&(_, hz)| hz < (0.42 * rate).min(14_000.0))
            .collect();
        let mut slowest = f64::MAX;
        let groups = rows
            .chunks(LANES)
            .map(|chunk| {
                let mut g = Group::default();
                for (i, &(k, hz)) in chunk.iter().enumerate() {
                    let w = TAU * hz;
                    let couple = (span.couple)(hz);
                    let loss = air(hz)
                        + inside(hz, span.stiff * k * k)
                        + span.tension / span.length * (span.drain)(hz) * couple * couple;
                    slowest = slowest.min(loss);
                    let fade = (-loss / rate).exp();
                    g.turn[0][i] = ((w / rate).cos() * fade) as f32;
                    g.turn[1][i] = ((w / rate).sin() * fade) as f32;
                    g.loss[i] = (loss / rate) as f32;
                    g.angle[i] = (w / rate) as f32;
                    let wide = PI * k * span.width / (2.0 * span.length);
                    let shape =
                        (PI * k * span.point / span.length).sin() * (wide.sin() / wide.max(1e-9));
                    g.pluck[i] = (2.0 * shape / (DENSITY * span.length * w * rate)) as f32;
                    let sign = if (chunk[i].0 as usize).is_multiple_of(2) {
                        1.0
                    } else {
                        -1.0
                    };
                    g.shake[i] = (sign * 2.0 / (PI * k * w) * couple) as f32;
                    g.pull[i] = (-sign * span.tension * k * PI / span.length * couple) as f32;
                    g.slope[i] = (k * PI / span.length) as f32;
                    g.end[i] = (span.tension * k * PI / span.length * couple) as f32;
                }
                g.base = g.turn;
                g
            })
            .collect();
        Line {
            groups,
            alive: false,
            slowest,
        }
    }
    pub fn stop(&mut self) {
        self.groups.iter_mut().for_each(|g| {
            g.now = Default::default();
            g.still = true;
        });
        self.alive = false;
    }
    /// 減り方を、標準の 1 + more 倍にする
    pub fn ring(&mut self, more: f32) {
        for g in &mut self.groups {
            for i in 0..LANES {
                let fade = (-g.loss[i] * more).exp();
                for c in 0..2 {
                    g.turn[c][i] = g.base[c][i] * fade;
                }
            }
        }
    }
    pub fn wake(&mut self) {
        self.groups.iter_mut().for_each(|g| g.still = false);
        self.alive = true;
    }
    /// 聞こえなくなったら止める
    pub fn check(&mut self) {
        for g in self.groups.iter_mut().filter(|g| !g.still) {
            if (0..LANES).all(|i| (g.now[0][i].abs() + g.now[1][i].abs()) * g.slope[i] < STILL) {
                g.now = Default::default();
                g.still = true;
            }
        }
        self.alive = self.groups.iter().any(|g| !g.still);
    }
    /// 1 サンプル進める。返すのは、柱を押す力 N、傾きの 2 乗の和、竜角を押す力 N。
    /// bend は高さの比 −1、keep は残す割合
    pub fn next(&mut self, pluck: f32, shake: f32, bend: f32, keep: f32) -> (f32, f32, f32) {
        if bend == 0.0 && keep == 1.0 {
            self.step::<false>(pluck, shake, bend, keep)
        } else {
            self.step::<true>(pluck, shake, bend, keep)
        }
    }
    #[inline]
    fn step<const BENT: bool>(
        &mut self,
        pluck: f32,
        shake: f32,
        bend: f32,
        keep: f32,
    ) -> (f32, f32, f32) {
        let mut force = [0.0f32; LANES];
        let (mut steep, mut end) = (force, force);
        for g in self.groups.iter_mut().filter(|g| !g.still) {
            // 1 段ずつ 8 個まとめて計算する。1 つのループに書くと、まとめて計算されない
            let [mut c, mut s] = g.turn;
            if BENT {
                let a = each(|i| g.angle[i] * bend);
                let b = each(|i| a[i] * a[i]);
                // cos は 4 次まで取る。2 次で止めると、曲げた高い振動ほど早く減る
                let ds = each(|i| a[i] - a[i] * b[i] / 6.0);
                let dc = each(|i| 1.0 - b[i] / 2.0 + b[i] * b[i] / 24.0);
                (c, s) = (
                    each(|i| (c[i] * dc[i] - s[i] * ds[i]) * keep),
                    each(|i| (s[i] * dc[i] + c[i] * ds[i]) * keep),
                );
            }
            let x = g.now[0];
            let w = each(|i| g.now[1][i] + pluck * g.pluck[i] + shake * g.shake[i] + FAINT);
            let q = each(|i| x[i] * c[i] + w[i] * s[i]);
            g.now = [q, each(|i| w[i] * c[i] - x[i] * s[i])];
            force = each(|i| force[i] + q[i] * g.pull[i]);
            end = each(|i| end[i] + q[i] * g.end[i]);
            let t = each(|i| q[i] * g.slope[i]);
            steep = each(|i| steep[i] + t[i] * t[i]);
        }
        (force.iter().sum(), steep.iter().sum(), end.iter().sum())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::press::{TENSION, length};
    /// ゆっくり押した弦の柱にかかる力は、つり合いの式と同じ
    #[test]
    fn balances_a_slow_push() {
        let l = length(394.0);
        let mut line = Line::new(
            &Span {
                length: l,
                tension: TENSION,
                detune: 1.0,
                stiff: 0.0,
                point: 0.4 * l,
                width: 1.0e-4,
                most: 200,
                couple: &|_| 1.0,
                drain: &|_| 0.0,
            },
            48_000.0,
        );
        let mut last = 0.0;
        for t in 0..48_000 {
            let f = (t as f32 / 24_000.0).min(1.0) * 10.0;
            last = line.next(f, 0.0, 0.0, 0.9995).0;
        }
        let want = 10.0 * 0.4; // てこのつり合い。柱側が受ける分
        assert!(
            (f64::from(last) - want).abs() < 0.05 * want,
            "{last} {want}"
        );
    }
    /// 高さを上げても、高い振動の減り方は変わらない
    #[test]
    fn bends_without_extra_loss() {
        let left = |bend: f32| {
            let mut line = Line::new(
                &Span {
                    length: length(10_000.0),
                    tension: TENSION,
                    detune: 1.0,
                    stiff: 0.0,
                    point: 0.005,
                    width: 1.0e-4,
                    most: 1,
                    couple: &|_| 1.0,
                    drain: &|_| 0.0,
                },
                48_000.0,
            );
            line.next(1.0, 0.0, bend, 1.0);
            let mut part = |n: usize| {
                (0..n)
                    .map(|_| line.next(0.0, 0.0, bend, 1.0).1)
                    .sum::<f32>()
            };
            let early = part(480);
            part(1_440);
            10.0 * (part(480) / early).log10()
        };
        let (flat, bent) = (left(1.0e-6), left(0.26));
        assert!((flat - bent).abs() < 0.5, "{flat} {bent}");
    }
}
