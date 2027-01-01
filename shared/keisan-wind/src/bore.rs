//! 管の中の空気。寸法から入口の響きやすさを計算し、時間の計算に使える共鳴の集まりに直す
use std::f64::consts::{PI, TAU};
use std::ops::{Add, Div, Mul, Sub};

pub const C: f64 = 346.0; // 息で温まった空気の音速 m/s
pub const RHO: f64 = 1.18;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Z(pub f64, pub f64);
impl Add for Z {
    type Output = Z;
    fn add(self, o: Z) -> Z {
        Z(self.0 + o.0, self.1 + o.1)
    }
}
impl Sub for Z {
    type Output = Z;
    fn sub(self, o: Z) -> Z {
        Z(self.0 - o.0, self.1 - o.1)
    }
}
impl Mul for Z {
    type Output = Z;
    fn mul(self, o: Z) -> Z {
        Z(self.0 * o.0 - self.1 * o.1, self.0 * o.1 + self.1 * o.0)
    }
}
impl Div for Z {
    type Output = Z;
    fn div(self, o: Z) -> Z {
        let d = o.0 * o.0 + o.1 * o.1;
        Z(
            (self.0 * o.0 + self.1 * o.1) / d,
            (self.1 * o.0 - self.0 * o.1) / d,
        )
    }
}
impl Mul<f64> for Z {
    type Output = Z;
    fn mul(self, k: f64) -> Z {
        Z(self.0 * k, self.1 * k)
    }
}
impl Z {
    pub fn size(self) -> f64 {
        self.0.hypot(self.1)
    }
}
const ONE: Z = Z(1.0, 0.0);

/// 管の 1 切れ：長さと半径。hole があれば、その先の端に横穴が開いている
#[derive(Clone, Copy, Debug)]
pub struct Piece {
    pub long: f64,
    pub wide: f64,
    pub hole: Option<(f64, f64)>, // 半径、深さ
}

/// 端が開いた管の、外の空気の重さと、逃げる音
fn mouth(w: f64, a: f64) -> Z {
    let x = w / C * a;
    let r = 0.25 * x * x / (1.0 + 0.25 * x * x);
    let m = 0.6133 * x / (1.0 + 0.37 * x * x);
    Z(r, m) * (RHO * C / (PI * a * a))
}
/// 開いた横穴
fn side(w: f64, b: f64, deep: f64) -> Z {
    let x = w / C * b;
    let size = RHO * C / (PI * b * b);
    Z(0.25 * x * x + 0.004, w / C * (deep + 1.4 * b)) * size
}
/// 切れの両端の関係：cosh、sinh、太さごとの比
fn piece(w: f64, p: &Piece) -> (Z, Z, f64) {
    let root = (w / TAU).sqrt();
    let loss = 3.0e-5 * root / p.wide;
    let k = w / C * (1.0 + 1.65e-3 / (p.wide * root));
    let (x, y) = (loss * p.long, k * p.long);
    let (s, c) = y.sin_cos();
    (
        Z(x.cosh() * c, x.sinh() * s),
        Z(x.sinh() * c, x.cosh() * s),
        RHO * C / (PI * p.wide * p.wide),
    )
}
/// 入口の圧力 / 流量
pub fn look(w: f64, pieces: &[Piece], shut: bool) -> Z {
    let last = pieces[pieces.len() - 1].wide;
    let mut z = if shut { Z(1.0e12, 0.0) } else { mouth(w, last) };
    for p in pieces.iter().rev() {
        if let Some((b, deep)) = p.hole {
            let h = side(w, b, deep);
            z = z * h / (z + h);
        }
        let (c, s, r) = piece(w, p);
        z = (z * c + s * r) / (z * s * (1.0 / r) + c);
    }
    z
}
/// 入口に流量 1 を入れたとき、外へ出る流量の合計。pass があれば、その番号の切れを先へ進む波の圧力
fn leave(w: f64, pieces: &[Piece], shut: bool, pass: Option<usize>) -> Z {
    // 端から見た値をためておき、入口から順にたどる
    let last = pieces[pieces.len() - 1].wide;
    let mut z = if shut { Z(1.0e12, 0.0) } else { mouth(w, last) };
    let mut ends = vec![Z::default(); pieces.len()];
    for (p, end) in pieces.iter().zip(&mut ends).rev() {
        *end = z;
        if let Some((b, deep)) = p.hole {
            let h = side(w, b, deep);
            z = z * h / (z + h);
        }
        let (c, s, r) = piece(w, p);
        z = (z * c + s * r) / (z * s * (1.0 / r) + c);
    }
    let (mut p, mut u, mut out) = (z, ONE, Z::default());
    for (i, x) in pieces.iter().enumerate() {
        let (c, s, r) = piece(w, x);
        if pass == Some(i) {
            return (p + u * r) * 0.5;
        }
        (p, u) = (p * c - u * s * r, u * c - p * s * (1.0 / r));
        if let Some((b, deep)) = x.hole {
            out = out + p / side(w, b, deep);
            u = p / ends[i];
        }
    }
    if shut { out } else { out + u }
}

/// 共鳴 1 つ。入口の圧力と、外へ出る音への効き方
#[derive(Clone, Copy, Debug, Default)]
pub struct Mode {
    pub w: f64,
    pub fall: f64,
    pub push: f64, // 圧力。入口の太さで割った値
    pub out: Z,
}

/// 管の何を使って鳴らすか
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Gate {
    Closed,             // リード・唇。圧力が大きくなる高さで鳴る
    Open { mass: f64 }, // 空気の流れ。流量が大きくなる高さで鳴る。歌口の空気の重さ（長さ / 面積）
}
/// 鳴りやすさ。Closed では圧力 / 流量、Open では流量 / 圧力。どちらも管の太さで割って 1 前後にする
fn ease(w: f64, pieces: &[Piece], shut: bool, gate: Gate, unit: f64) -> Z {
    let z = look(w, pieces, shut) * (1.0 / unit);
    match gate {
        Gate::Closed => z,
        Gate::Open { mass } => {
            let x = w * RHO * mass / unit;
            ONE / (z + Z(0.02 + 0.02 * x * x, x))
        }
    }
}

/// 高さ hz が number 番目の共鳴になるように、管の長さを決める。make は長さから管を作る
pub fn fit(
    make: &dyn Fn(f64) -> Vec<Piece>,
    gate: Gate,
    shut: bool,
    hz: f64,
    number: usize,
    guess: f64,
    brass: bool,
) -> f64 {
    // 入口で跳ね返る波の遅れを、低い音から順に数えると、何番目の共鳴まで来たかが分かる
    let past = |long: f64| -> f64 {
        let pieces = make(long);
        if brass {
            // 金管は、山がはっきりしているので、山の数をそのまま数える
            let step = hz / number as f64 / 30.0;
            let size: Vec<f64> = (1..=30 * number + 1)
                .map(|i| ease(TAU * step * i as f64, &pieces, shut, gate, 1.0).size())
                .collect();
            return size
                .windows(3)
                .filter(|s| s[1] > s[0] && s[1] >= s[2])
                .count() as f64;
        }
        let steps = 48 * number;
        let all: Vec<Z> = (0..=steps)
            .map(|i| {
                let w = TAU * hz * (0.03 + 0.97 * i as f64 / steps as f64);
                ease(
                    w,
                    &pieces,
                    shut,
                    gate,
                    RHO * C / (PI * pieces[0].wide.powi(2)),
                )
            })
            .collect();
        // 山と谷の真ん中の大きさを基準にすると、向きがなめらかに回り、数え落とさない
        let mean = all.iter().map(|z| z.size().ln()).sum::<f64>() / all.len() as f64;
        let (mut last, mut sum, mut start) = (0.0, 0.0, 0.0);
        for (i, z) in all.iter().enumerate() {
            let z = *z * (-mean).exp();
            let r = (z - ONE) / (z + ONE);
            let a = r.1.atan2(r.0);
            if i == 0 {
                // 低い端の向きは π（鳴りにくい）か 0（鳴りやすい）
                let hard = a.abs() > 0.5 * PI;
                sum = if hard && a < 0.0 { a + TAU } else { a };
                start = if hard { TAU } else { 0.0 };
            } else {
                let d = a - last;
                sum += d - TAU * (d / TAU).round();
            }
            last = a;
        }
        (start - sum) / TAU
    };
    let (mut low, mut high) = (guess * 0.3, guess * 2.0);
    for _ in 0..30 {
        let mid = 0.5 * (low + high);
        if past(mid) < number as f64 {
            low = mid
        } else {
            high = mid
        }
    }
    0.5 * (low + high)
}

/// hz のいちばん近くにある山の高さ。number 番目の共鳴の隣の山には移らない
pub fn near(pieces: &[Piece], gate: Gate, hz: f64, number: usize) -> f64 {
    let unit = RHO * C / (PI * pieces[0].wide.powi(2));
    let wide = (0.4 / number as f64).min(0.14);
    let at = |i: i32| hz * (1.0 + wide * f64::from(i) / 40.0);
    let see = |hz: f64| ease(TAU * hz, pieces, false, gate, unit).size();
    let size: Vec<f64> = (-41..=41).map(|i| see(at(i))).collect();
    let top = (1..82)
        .filter(|&i| size[i] > size[i - 1] && size[i] >= size[i + 1])
        .min_by_key(|i| i.abs_diff(41));
    let Some(top) = top else {
        // 穴の影響が大きい鍵では、山がもっと上へ動いている。上へ向かって、はじめの山を探す
        let mut last = [size[81], size[82]];
        for i in 42..(0.6 / wide * 40.0) as i32 {
            let now = see(at(i));
            if last[1] > last[0] && last[1] >= now {
                return at(i - 1);
            }
            last = [last[1], now];
        }
        return hz;
    };
    // 山の頂上を、両隣の大きさから細かく求める
    let [a, b, c] = [size[top - 1], size[top], size[top + 1]];
    at(top as i32 - 41) + 0.5 * (a - c) / (a - 2.0 * b + c) * hz * wide / 40.0
}

/// 共鳴を取り出す。top より下の山を、count 個まで
pub fn modes(
    pieces: &[Piece],
    gate: Gate,
    shut: bool,
    step: f64,
    top: f64,
    count: usize,
    pass: Option<usize>,
) -> Vec<Mode> {
    let unit = RHO * C / (PI * pieces[0].wide.powi(2));
    let n = (top / step) as usize;
    let at = |i: usize| TAU * step * (i as f64 + 1.0);
    let see: Vec<Z> = (0..n)
        .map(|i| ease(at(i), pieces, shut, gate, unit))
        .collect();
    let mut found = Vec::new();
    for i in 1..n - 1 {
        let [a, b, c] = [see[i - 1], see[i], see[i + 1]].map(|z| z.size());
        if b > a && b >= c && found.len() < count {
            // 山の頂上を細かく探し、そこでの傾きから、減り方を求める
            let (mut w, mut h) = (at(i), TAU * step);
            for _ in 0..9 {
                let [a, b, c] = [w - h, w, w + h].map(|w| ease(w, pieces, shut, gate, unit).size());
                let d = a - 2.0 * b + c;
                if d < 0.0 {
                    w += (0.5 * (a - c) / d).clamp(-1.0, 1.0) * h;
                }
                h *= 0.5;
            }
            let [a, b, c] = [w - h, w, w + h].map(|w| ease(w, pieces, shut, gate, unit));
            let fall = (b.size() * 2.0 * h / (c - a).size()).clamp(2.0, 2.0e4);
            found.push(Mode {
                w,
                fall,
                ..Mode::default()
            });
        }
    }
    // 共鳴の大きさ。負の値を許さないので、時間の計算で音が勝手に増えない
    let m = found.len();
    let wave = |w: f64, f: &Mode| ONE / Z(f.fall, w - f.w) + ONE / Z(f.fall, w + f.w);
    let basis: Vec<Vec<Z>> = found
        .iter()
        .map(|f| (0..n).map(|i| wave(at(i), f)).collect())
        .collect();
    let weigh: Vec<f64> = see.iter().map(|z| 1.0 / (0.3 + z.size())).collect();
    let dot = |a: &[Z], b: &[Z]| -> f64 {
        (0..n)
            .map(|i| weigh[i] * (a[i].0 * b[i].0 + a[i].1 * b[i].1))
            .sum()
    };
    let grid: Vec<Vec<f64>> = basis
        .iter()
        .map(|a| basis.iter().map(|b| dot(a, b)).collect())
        .collect();
    let goal: Vec<f64> = basis.iter().map(|a| dot(a, &see)).collect();
    let mut x = vec![0.0; m];
    for _ in 0..200 {
        for i in 0..m {
            let rest: f64 = (0..m).filter(|&j| j != i).map(|j| grid[i][j] * x[j]).sum();
            x[i] = ((goal[i] - rest) / grid[i][i]).max(0.0);
        }
    }
    found.iter_mut().zip(&x).for_each(|(f, x)| f.push = *x);
    // 外への音。遠くの圧力は、出ていく流量の変わる速さに比例する
    let far: Vec<Z> = (0..n)
        .map(|i| {
            let w = at(i);
            let flow = leave(w, pieces, shut, pass);
            if pass.is_some() {
                return flow * (1.0 / unit);
            }
            let all = match gate {
                Gate::Closed => flow,
                // 歌口からも、逆向きの流れが出る
                Gate::Open { .. } => (flow - ONE) * see[i],
            };
            Z(0.0, w * 1.0e-4) * all
        })
        .collect();
    // 2m 個の実数（cos と sin の効き方）を、最小二乗で決める
    let parts: Vec<Vec<Z>> = found
        .iter()
        .flat_map(|f| {
            let pair = |sign: f64| -> Vec<Z> {
                (0..n)
                    .map(|i| {
                        let (a, b) = (ONE / Z(f.fall, at(i) - f.w), ONE / Z(f.fall, at(i) + f.w));
                        if sign > 0.0 {
                            a + b
                        } else {
                            (a - b) * Z(0.0, 1.0)
                        }
                    })
                    .collect()
            };
            [pair(1.0), pair(-1.0)]
        })
        .collect();
    let even: Vec<f64> = (0..n).map(|i| 1.0 / (0.05 + far[i].size())).collect();
    let dot = |a: &[Z], b: &[Z]| -> f64 {
        (0..n)
            .map(|i| even[i] * (a[i].0 * b[i].0 + a[i].1 * b[i].1))
            .sum()
    };
    let size = 2 * m;
    let mut grid: Vec<Vec<f64>> = (0..size)
        .map(|i| {
            let mut row: Vec<f64> = (0..size).map(|j| dot(&parts[i], &parts[j])).collect();
            row[i] *= 1.0 + 1.0e-4;
            row.push(dot(&parts[i], &far));
            row
        })
        .collect();
    for i in 0..size {
        let best = (i..size)
            .max_by(|&a, &b| grid[a][i].abs().total_cmp(&grid[b][i].abs()))
            .unwrap();
        grid.swap(i, best);
        let row = grid[i].clone();
        for other in grid.iter_mut().skip(i + 1) {
            let k = other[i] / row[i];
            (i..=size).for_each(|j| other[j] -= k * row[j]);
        }
    }
    let mut y = vec![0.0; size];
    for i in (0..size).rev() {
        let rest: f64 = (i + 1..size).map(|j| grid[i][j] * y[j]).sum();
        y[i] = (grid[i][size] - rest) / grid[i][i];
    }
    for (i, f) in found.iter_mut().enumerate() {
        f.out = Z(y[2 * i], y[2 * i + 1]);
    }
    found
}
