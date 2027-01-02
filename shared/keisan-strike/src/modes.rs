//! 寸法から、膜・棒・板の揺れ方（高さ、形、空気への逃げ方）を求める
use std::f64::consts::{PI, TAU};

pub const AIR: f64 = 1.2; // kg/m³
pub const C: f64 = 343.0;
pub const SLOPES: usize = 12; // 板のゆがみを見る 6 か所の、縦と横

/// 揺れ方 1 つ。q'' + 2 fall q' + w² q = push・力。見える動きは push・q の和
#[derive(Clone, Copy, Debug, Default)]
pub struct Mode {
    pub w: f64,
    pub fall: f64,
    pub push: f64,            // 叩く所での動きやすさ 1/√kg
    pub out: [f64; 2],        // 加速度から、左右の耳の圧力へ
    pub stretch: f64,         // 膜を伸ばす度合い
    pub feed: f64,            // 共鳴管へ送る動き
    pub touch: [f64; 8],      // ほかの物（響き線、鈴、相手の板）が触れる所での動き
    pub slope: [f64; SLOPES], // 板の傾き（点ごとに縦と横）
}

/// ベッセル関数 J_m の表
pub struct Bessel(Vec<Vec<f64>>);
const STEP: f64 = 0.05;
impl Bessel {
    pub fn new(orders: usize, far: f64) -> Bessel {
        let n = (far / STEP) as usize + 3;
        let mut all = vec![vec![0.0; n]; orders];
        all[0][0] = 1.0; // x = 0
        for i in 1..n {
            let x = i as f64 * STEP;
            // 十分に高い次数を仮の値で始め、J(m−1) = 2m/x・J(m) − J(m+1) で下りる。最後に J0 + 2ΣJ(2k) = 1 で大きさを決める
            let start = (orders as f64).max(x) as usize + 60;
            let (mut high, mut now, mut sum) = (0.0f64, 1.0e-300f64, 0.0f64);
            for m in (0..start).rev() {
                let low = 2.0 * (m + 1) as f64 / x * now - high;
                (high, now) = (now, low);
                if now.abs() > 1.0e250 {
                    (high, now, sum) = (high * 1.0e-250, now * 1.0e-250, sum * 1.0e-250);
                    all[m.min(orders)..]
                        .iter_mut()
                        .for_each(|j| j[i] *= 1.0e-250);
                }
                if m < orders {
                    all[m][i] = now;
                }
                if m % 2 == 0 {
                    sum += if m == 0 { now } else { 2.0 * now };
                }
            }
            all.iter_mut().for_each(|j| j[i] /= sum);
        }
        Bessel(all)
    }
    pub fn at(&self, m: usize, x: f64) -> f64 {
        let t = &self.0[m];
        let u = (x / STEP).min(t.len() as f64 - 2.001);
        let i = u as usize;
        t[i] + (t[i + 1] - t[i]) * (u - i as f64)
    }
}

/// 三重対角の対称行列の、小さい方から n 個の固有値と固有ベクトル
fn eigen(d: &[f64], e: &[f64], n: usize) -> Vec<(f64, Vec<f64>)> {
    let below = |x: f64| {
        let (mut count, mut q) = (0, 1.0);
        for i in 0..d.len() {
            let off = if i == 0 { 0.0 } else { e[i - 1] * e[i - 1] };
            q = d[i] - x - off / if q == 0.0 { 1.0e-300 } else { q };
            count += usize::from(q < 0.0);
        }
        count
    };
    let top = (0..d.len())
        .map(|i| {
            d[i] + e.get(i).map_or(0.0, |x| x.abs()) + if i > 0 { e[i - 1].abs() } else { 0.0 }
        })
        .fold(0.0, f64::max);
    (0..n)
        .map(|k| {
            let (mut a, mut b) = (0.0, top);
            for _ in 0..70 {
                let c = 0.5 * (a + b);
                if below(c) > k { b = c } else { a = c }
            }
            let x = 0.5 * (a + b) * (1.0 + 1.0e-10);
            // 逆反復を 3 回
            let mut v: Vec<f64> = (0..d.len()).map(|i| 1.0 + 0.1 * (i as f64).sin()).collect();
            for _ in 0..3 {
                let (mut c, mut y) = (vec![0.0; d.len()], v.clone());
                let mut p = d[0] - x;
                y[0] /= p;
                for i in 1..d.len() {
                    c[i - 1] = e[i - 1] / p;
                    p = d[i] - x - e[i - 1] * c[i - 1];
                    y[i] = (y[i] - e[i - 1] * y[i - 1]) / p;
                }
                for i in (0..d.len() - 1).rev() {
                    y[i] -= c[i] * y[i + 1];
                }
                let size = y.iter().map(|x| x * x).sum::<f64>().sqrt();
                v = y.iter().map(|x| x / size).collect();
            }
            (x, v)
        })
        .collect()
}

/// 丸い膜 1 枚
#[derive(Clone, Copy, Debug)]
pub struct Skin {
    pub wide: f64,         // 半径 m
    pub heavy: f64,        // 重さ kg/m²
    pub paste: (f64, f64), // 中央に塗った重り：半径の比、重さの倍率（1 なら無し）
    pub edge: (f64, f64),  // 縁の重ね皮：始まる半径の比、重さの倍率
    pub stiff: f64,        // 皮の硬さ（曲げ）m
}
/// 膜の揺れ方 1 つ（1 枚だけ、空気の重さ込み）
pub struct Shape {
    pub m: usize,
    pub w: f64,
    pub air: f64,        // 空気へ逃げる速さ 1/s
    pub shape: Vec<f64>, // 半径ごとの形。∫∫ 重さ・形² = 1
    pub step: f64,
}
impl Shape {
    pub fn at(&self, r: f64) -> f64 {
        let u = (r / self.step - 0.5).clamp(0.0, self.shape.len() as f64 - 1.001);
        let i = u as usize;
        self.shape[i] + (self.shape[i + 1] - self.shape[i]) * (u - i as f64)
    }
    pub fn volume(&self) -> f64 {
        if self.m > 0 {
            return 0.0;
        }
        self.shape
            .iter()
            .enumerate()
            .map(|(i, u)| TAU * u * (i as f64 + 0.5) * self.step * self.step)
            .sum()
    }
    /// 近くに置いたマイク（面からの高さ high、中心からのずれ off）に届く圧力。加速度 1 あたり。向き turns ごとに返す
    pub fn heard<const K: usize>(
        &self,
        high: f64,
        off: f64,
        turns: [f64; K],
        b: &[f64],
    ) -> [f64; K] {
        // 面の各点から届く波を足す。向きの繰り返しは cos(m φ) の対称を使って 1 周ぶん足す
        let (n, around) = (self.shape.len(), b.len());
        let wave: Vec<f64> = (0..around)
            .map(|j| (self.m as f64 * TAU * (j as f64 + 0.5) / around as f64).cos())
            .collect();
        let (mut re, mut im) = (0.0, 0.0);
        for i in (0..n).step_by(3) {
            let r = (i as f64 + 1.5) * self.step;
            let u = self.shape[(i + 1).min(n - 1)] * r * 3.0 * self.step * TAU / around as f64;
            for (wave, cos) in wave.iter().zip(b) {
                let far = (high * high + r * r + off * off - 2.0 * r * off * cos).sqrt();
                let a = wave * u / far;
                let (s, c) = (self.w / C * far).sin_cos();
                re += a * c;
                im += a * s;
            }
        }
        let sign = if re + im < 0.0 { -1.0 } else { 1.0 };
        let size = sign * AIR / TAU * (re * re + im * im).sqrt();
        turns.map(|turn| size * (self.m as f64 * turn).cos())
    }
}
/// 半径 1、張り 1 にそろえた膜の、揺れ方 1 つ。大きさと張りを変えても形は同じなので、全部の鍵で使い回す
pub struct Form {
    m: usize,
    ring: usize, // 内側から何番目の輪か
    x: f64,      // 揺れの速さの 2 乗（空気なし）
    shape: Vec<f64>,
    parts: Vec<(f64, f64)>, // 形を波の細かさ（κ）に分けたもの
    step: f64,              // κ の刻み
}
impl Skin {
    /// m 周、n 輪までの形
    pub fn forms(&self, b: &Bessel, orders: usize, rings: usize) -> Vec<Form> {
        const N: usize = 90;
        let h = 1.0 / N as f64;
        let heavy = |i: usize| {
            let x = (i as f64 + 0.5) / N as f64;
            let soft = |x: f64| 1.0 / (1.0 + (x * 25.0).exp());
            self.heavy
                * (1.0
                    + (self.paste.1 - 1.0) * soft(x - self.paste.0)
                    + (self.edge.1 - 1.0) * soft(self.edge.0 - x))
        };
        let mut all = Vec::new();
        for m in 0..orders {
            let r = |i: usize| (i as f64 + 0.5) * h;
            let weight: Vec<f64> = (0..N).map(|i| heavy(i) * r(i)).collect();
            let d: Vec<f64> = (0..N)
                .map(|i| {
                    let (inner, outer) = (i as f64 * h, (i as f64 + 1.0) * h);
                    let wall = if i == N - 1 { 2.0 * outer } else { outer };
                    ((inner + wall) / (h * h) + (m * m) as f64 / r(i)) / weight[i]
                })
                .collect();
            let e: Vec<f64> = (0..N - 1)
                .map(|i| -(i as f64 + 1.0) * h / (h * h) / (weight[i] * weight[i + 1]).sqrt())
                .collect();
            let turns = if m == 0 { TAU } else { PI };
            // 丸い揺れだけが空気を押しのける。当たった瞬間の高い音はここから出るので、細かい輪まで使う
            let rings = if m == 0 && orders > 2 { 28 } else { rings };
            for (ring, (x, v)) in eigen(&d, &e, rings).into_iter().enumerate() {
                let shape: Vec<f64> = v
                    .iter()
                    .zip(&weight)
                    .map(|(v, w)| v / (w * h * turns).sqrt())
                    .collect();
                // 動かす空気の重さと、逃げる音のために、形を波の細かさ（κ）に分ける
                let far = (2.5 * (x * self.heavy).sqrt() + 12.0).min(125.0);
                let parts = (0..120)
                    .map(|j| {
                        let k = far * (j as f64 + 0.5) / 120.0;
                        let y: f64 = (0..N)
                            .map(|i| shape[i] * b.at(m, k * r(i)) * r(i) * h)
                            .sum();
                        (k, y * y * turns)
                    })
                    .collect();
                let step = far / 120.0;
                all.push(Form {
                    m,
                    ring,
                    x,
                    shape,
                    parts,
                    step,
                });
            }
        }
        all
    }
    /// 張り tension N/m のときの揺れ方。sides は空気に触れる面の数
    pub fn shapes<'a>(
        &self,
        forms: impl IntoIterator<Item = &'a Form>,
        tension: f64,
        sides: f64,
        top: f64,
    ) -> Vec<Shape> {
        let a = self.wide;
        let mut all = Vec::new();
        for form in forms {
            // 曲げの硬さで、高い揺れほど少し上がる
            let x = form.x * tension / (a * a);
            let k2 = form.x * self.heavy / (a * a);
            let w0 = (x * (1.0 + self.stiff * self.stiff * k2)).sqrt();
            let dk = form.step / a;
            let (mut w, mut lost, mut extra) = (w0, 0.0, 0.0);
            for _ in 0..12 {
                let q = w / C;
                (lost, extra) = (0.0, 0.0);
                for &(k, y) in &form.parts {
                    let (k, y) = (k / a, y * a * a);
                    // κ の刻みの中で、1/√ の特異点を積分しておく
                    let (a, z) = (k - 0.5 * dk, k + 0.5 * dk);
                    let inside = |k: f64| (q * q - k.min(q) * k.min(q)).sqrt();
                    let outside = |k: f64| (k.max(q) * k.max(q) - q * q).sqrt();
                    lost += y * (inside(a) - inside(z));
                    extra += y * (outside(z) - outside(a));
                }
                let mass = 1.0 + sides * AIR * extra;
                w = 0.5 * w + 0.5 * w0 / mass.sqrt();
            }
            let mass = 1.0 + sides * AIR * extra;
            if w > top * TAU {
                continue;
            }
            all.push(Shape {
                m: form.m,
                w,
                air: 0.5 * AIR * w * lost / mass,
                shape: form.shape.iter().map(|u| u / (a * mass.sqrt())).collect(),
                step: a / form.shape.len() as f64,
            });
        }
        all.sort_by(|a, b| a.w.total_cmp(&b.w));
        all
    }
}
impl Form {
    /// 音の高さを決める、低い揺れか（orders 周未満、内側から 3 輪）
    pub fn low(&self, orders: usize) -> bool {
        self.m < orders && self.ring < 3
    }
}

/// 両端が自由な棒の揺れ方。thick(x) は中央を 0 とした位置 −0.5〜0.5 の厚さの比
pub struct Beam {
    /// 最も低い揺れに対する高さの比
    pub ratio: Vec<f64>,
    /// 位置 −0.5〜0.5 を 2N 等分した点での形。棒の重さを 1 としたとき ∫ 重さ・形² = 1
    pub shape: Vec<Vec<f64>>,
    /// f = scale・√(E/ρ)・厚さ/長さ²
    pub scale: f64,
    /// ずれ変形と回転の慣性で下がる割合。(厚さ/長さ)² を掛けて r とすると、高さは 1/√(1+r) 倍
    pub shear: Vec<f64>,
}
const CUTS: usize = 28;
impl Beam {
    /// fixed なら、左の端を留めた棒（音叉の片腕）
    pub fn new(thick: &dyn Fn(f64) -> f64, count: usize, fixed: bool) -> Beam {
        let n = 2 * (CUTS + 1);
        let l = 1.0 / CUTS as f64;
        let (mut k, mut m) = (vec![vec![0.0; n]; n], vec![vec![0.0; n]; n]);
        for i in 0..CUTS {
            let h = thick((i as f64 + 0.5) * l - 0.5);
            let (a, b) = (h * h * h / 12.0 / (l * l * l), h * l / 420.0);
            let ke = [
                [12.0, 6.0 * l, -12.0, 6.0 * l],
                [6.0 * l, 4.0 * l * l, -6.0 * l, 2.0 * l * l],
                [-12.0, -6.0 * l, 12.0, -6.0 * l],
                [6.0 * l, 2.0 * l * l, -6.0 * l, 4.0 * l * l],
            ];
            let me = [
                [156.0, 22.0 * l, 54.0, -13.0 * l],
                [22.0 * l, 4.0 * l * l, 13.0 * l, -3.0 * l * l],
                [54.0, 13.0 * l, 156.0, -22.0 * l],
                [-13.0 * l, -3.0 * l * l, -22.0 * l, 4.0 * l * l],
            ];
            for (r, (kr, mr)) in ke.iter().zip(&me).enumerate() {
                for c in 0..4 {
                    k[2 * i + r][2 * i + c] += a * kr[c];
                    m[2 * i + r][2 * i + c] += b * mr[c];
                }
            }
        }
        if fixed {
            for a in [&mut k, &mut m] {
                a.drain(0..2);
                a.iter_mut().for_each(|r| drop(r.drain(0..2)));
            }
        }
        let skip = if fixed { 0 } else { 2 };
        let found = general(&k, &m);
        let pick = &found[skip..skip + count];
        let w0 = pick[0].0.sqrt();
        Beam {
            ratio: pick.iter().map(|p| p.0.sqrt() / w0).collect(),
            shape: pick
                .iter()
                .map(|p| {
                    let mut v: Vec<f64> = p.1.iter().step_by(2).copied().collect();
                    if fixed {
                        v.insert(0, 0.0);
                    }
                    v
                })
                .collect(),
            scale: w0 / TAU,
            shear: pick
                .iter()
                .map(|p| {
                    // 曲がりのエネルギー（λ/2）に対する、ずれのエネルギーと、回転の運動の大きさ
                    let v: Vec<f64> = if fixed {
                        [0.0, 0.0].into_iter().chain(p.1.iter().copied()).collect()
                    } else {
                        p.1.clone()
                    };
                    (0..CUTS)
                        .map(|i| {
                            let h = thick((i as f64 + 0.5) * l - 0.5);
                            let (a, b) = (&v[2 * i..2 * i + 2], &v[2 * i + 2..2 * i + 4]);
                            let third =
                                (12.0 * (a[0] - b[0]) + 6.0 * l * (a[1] + b[1])) / (l * l * l);
                            let bend = h * h * h / 12.0;
                            let turn = (a[1] * a[1] + a[1] * b[1] + b[1] * b[1]) / 3.0;
                            l * (3.2 * (bend * third).powi(2) / h / p.0 + bend * turn)
                        })
                        .sum()
                })
                .collect(),
        }
    }
    pub fn at(&self, n: usize, x: f64) -> f64 {
        let u = ((x + 0.5) * CUTS as f64).clamp(0.0, CUTS as f64 - 0.001);
        let i = u as usize;
        self.shape[n][i] + (self.shape[n][i + 1] - self.shape[n][i]) * (u - i as f64)
    }
    /// 裏を深さ deep だけえぐった棒。wide はえぐる幅
    pub fn carved(deep: f64, wide: f64, count: usize) -> Beam {
        Beam::new(
            &move |x: f64| 1.0 - deep * (-(x.abs() / wide).powi(4)).exp(),
            count,
            false,
        )
    }
}
/// K v = λ M v を、ヤコビ法で解く。v は v・M・v = 1。小さい順
pub fn general(k: &[Vec<f64>], m: &[Vec<f64>]) -> Vec<(f64, Vec<f64>)> {
    let n = k.len();
    let mut l = vec![vec![0.0; n]; n];
    for i in 0..n {
        for j in 0..=i {
            let s: f64 = (0..j).map(|p| l[i][p] * l[j][p]).sum();
            l[i][j] = if i == j {
                (m[i][i] - s).sqrt()
            } else {
                (m[i][j] - s) / l[j][j]
            };
        }
    }
    let solve = |b: &[f64]| {
        let mut y = b.to_vec();
        for i in 0..n {
            let s: f64 = (0..i).map(|p| l[i][p] * y[p]).sum();
            y[i] = (y[i] - s) / l[i][i];
        }
        y
    };
    let half: Vec<Vec<f64>> = (0..n)
        .map(|c| solve(&(0..n).map(|r| k[r][c]).collect::<Vec<_>>()))
        .collect(); // L⁻¹K の列
    let mut a: Vec<Vec<f64>> = (0..n)
        .map(|r| solve(&(0..n).map(|c| half[c][r]).collect::<Vec<_>>()))
        .collect();
    let mut v: Vec<Vec<f64>> = (0..n)
        .map(|i| (0..n).map(|j| f64::from(u8::from(i == j))).collect())
        .collect();
    for _ in 0..14 {
        for p in 0..n {
            for q in p + 1..n {
                if a[p][q].abs() < 1.0e-14 * (a[p][p] * a[q][q]).abs().sqrt() {
                    continue;
                }
                let t = (a[q][q] - a[p][p]) / (2.0 * a[p][q]);
                let t = t.signum() / (t.abs() + (t * t + 1.0).sqrt());
                let c = 1.0 / (t * t + 1.0).sqrt();
                let s = t * c;
                for row in a.iter_mut() {
                    (row[p], row[q]) = (c * row[p] - s * row[q], s * row[p] + c * row[q]);
                }
                for i in 0..n {
                    (a[p][i], a[q][i]) = (c * a[p][i] - s * a[q][i], s * a[p][i] + c * a[q][i]);
                }
                for row in v.iter_mut() {
                    (row[p], row[q]) = (c * row[p] - s * row[q], s * row[p] + c * row[q]);
                }
            }
        }
    }
    let mut all: Vec<(f64, Vec<f64>)> = (0..n)
        .map(|j| {
            let mut y: Vec<f64> = (0..n).map(|i| v[i][j]).collect();
            for i in (0..n).rev() {
                let s: f64 = (i + 1..n).map(|p| l[p][i] * y[p]).sum();
                y[i] = (y[i] - s) / l[i][i];
            }
            (a[j][j].max(0.0), y)
        })
        .collect();
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    all
}

/// 浅く膨らんだ丸い金属の板。縁は自由
#[derive(Clone, Copy, Debug)]
pub struct Plate {
    pub wide: f64,  // 半径 m
    pub thick: f64, // m
    pub dome: f64,  // 膨らみの半径 m
    pub speed: f64, // √(E/ρ) m/s
    pub heavy: f64, // kg/m³
}
impl Plate {
    /// (周の数, 輪の数, 角周波数, 波の細かさ 1/m)
    pub fn waves(&self, top: f64) -> Vec<(usize, usize, f64, f64)> {
        let bend = self.thick * self.speed / 12.0f64.sqrt() / (1.0 - 0.33f64 * 0.33).sqrt();
        let mut all = Vec::new();
        for m in 0..160usize {
            for n in 0..60usize {
                if n == 0 && m < 2 {
                    continue;
                }
                // 縁が自由な円板の、知られている解に近い式
                let turn = 1.165 + (PI / 2.0 - 1.165) * n as f64 / (n as f64 + 0.6);
                let k = (PI * n as f64 + turn * m as f64) / self.wide;
                // 輪のない揺れは、膨らみを伸ばさずに曲がれる
                let curve = if n == 0 { 0.0 } else { self.speed / self.dome };
                let w = (bend * bend * k.powi(4) + curve * curve).sqrt();
                if w < top * TAU {
                    all.push((m, n, w, k));
                }
            }
        }
        all.sort_by(|a, b| a.2.total_cmp(&b.2));
        all
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// 教科書の値：空気のない丸い膜の高さの比と、両端が自由な棒の比
    #[test]
    fn textbook() {
        let b = Bessel::new(8, 80.0);
        assert!((b.at(0, 2.404_826)).abs() < 1.0e-3 && (b.at(1, 1.0) - 0.440_05).abs() < 1.0e-3);
        // 積分の式 J = 1/π∫cos(mθ − x sin θ)dθ と比べる
        let wide = Bessel::new(90, 200.0);
        for m in [0, 1, 7, 40, 89] {
            for i in [1, 2, 30, 900, 2400, 4000] {
                let x = i as f64 * STEP;
                let sum: f64 = (0..400)
                    .map(|j| PI * (j as f64 + 0.5) / 400.0)
                    .map(|t| (m as f64 * t - x * t.sin()).cos())
                    .sum();
                assert!((wide.0[m][i] - sum / 400.0).abs() < 1.0e-13, "{m} {x}");
            }
        }
        let skin = Skin {
            wide: 0.3,
            heavy: 0.25,
            paste: (0.3, 1.0),
            edge: (0.9, 1.0),
            stiff: 0.0,
        };
        let all = skin.shapes(&skin.forms(&b, 4, 2), 3000.0, 0.0, 9.0e9);
        let hz = (3000.0f64 / 0.25).sqrt() / 0.3 / TAU;
        for (m, n, j) in [
            (0, 0, 2.4048),
            (1, 0, 3.8317),
            (2, 0, 5.1356),
            (0, 1, 5.5201),
            (3, 0, 6.3802),
        ] {
            let w = all.iter().filter(|s| s.m == m).nth(n).unwrap().w / TAU;
            assert!((w / hz / j - 1.0).abs() < 3.0e-3, "{m},{n} {} {j}", w / hz);
        }
        let bar = Beam::new(&|_| 1.0, 4, false);
        for (r, j) in bar.ratio.iter().zip([1.0, 2.7565, 5.4039, 8.933]) {
            assert!((r / j - 1.0).abs() < 2.0e-3, "{r} {j}");
        }
        assert!((bar.scale - 1.0279).abs() < 2.0e-3, "{}", bar.scale);
        // 一様な棒の細かい揺れでは、(k・厚さ)²/12・(1 + 3.2) に近づく
        let k = 5.5 * PI;
        let fine = Beam::new(&|_| 1.0, 5, false).shear[4];
        assert!((fine / (k * k / 12.0 * 4.2) - 1.0).abs() < 0.15, "{fine}");
        let fork = Beam::new(&|_| 1.0, 3, true);
        assert!((fork.ratio[1] - 6.267).abs() < 0.02 && (fork.scale - 0.1615).abs() < 1.0e-3);
    }
    /// 半径 33 cm の釜の太鼓では、横に割れる揺れが 1 : 1.5 : 2 に近づく
    #[test]
    fn kettle() {
        let b = Bessel::new(8, 80.0);
        let skin = Skin {
            wide: 0.33,
            heavy: 0.262,
            paste: (0.3, 1.0),
            edge: (0.9, 1.0),
            stiff: 0.0,
        };
        let all = skin.shapes(&skin.forms(&b, 6, 1), 4400.0, 2.0, 9.0e9);
        let get = |m| all.iter().find(|s| s.m == m).unwrap();
        for m in 1..6 {
            println!(
                "({m},1) {:.1} Hz 比 {:.3} 空気へ逃げる速さ {:.2}",
                get(m).w / TAU,
                get(m).w / get(1).w,
                get(m).air
            );
        }
        assert!(
            (get(2).w / get(1).w - 1.5).abs() < 0.06 && (get(3).w / get(1).w - 1.98).abs() < 0.1
        );
    }
}
