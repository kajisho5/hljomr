//! 胴の響きを式から作る。じかに届く音と、共鳴の群れを足す
use crate::set::Body;
use grand_engine::conv::Fft;
use grand_engine::keys::{along, chance};
use std::f64::consts::{PI, TAU};

pub fn db(x: f64) -> f64 {
    10.0_f64.powf(x / 20.0)
}
/// Hz の折れ線。高さは対数で読む
pub fn curve(points: &[(f64, f64)], hz: f64) -> f64 {
    let logs: Vec<_> = points.iter().map(|&(f, v)| (f.ln(), v)).collect();
    along(&logs, hz.max(1.0).ln())
}

const SIZE: usize = 4096;

/// 強さの形から、いちばん早く出る（最小位相の）応答を作る
fn early(shape: impl Fn(f64) -> f64, rate: f64) -> Vec<f64> {
    let fft = Fft::new(SIZE);
    let (mut re, mut im) = (vec![0.0f32; SIZE], vec![0.0f32; SIZE]);
    for i in 0..=SIZE / 2 {
        let x = shape(i as f64 * rate / SIZE as f64).max(1.0e-4).ln() as f32;
        re[i] = x;
        re[(SIZE - i) % SIZE] = x;
    }
    fft.run(&mut re, &mut im);
    for i in 0..SIZE {
        let k = if i == 0 || i == SIZE / 2 {
            1.0
        } else if i < SIZE / 2 {
            2.0
        } else {
            0.0
        };
        re[i] *= k / SIZE as f32;
        im[i] = 0.0;
    }
    fft.run(&mut re, &mut im);
    for i in 0..SIZE {
        let (size, turn) = (re[i].exp(), im[i]);
        re[i] = size * turn.cos();
        im[i] = -size * turn.sin(); // 共役で逆変換
    }
    fft.run(&mut re, &mut im);
    re.iter()
        .take(512)
        .map(|&x| f64::from(x) / SIZE as f64)
        .collect()
}

/// sounds[出口][入口]。入口 2 つは、楽器の左寄りと右寄り
pub fn sounds(body: &Body, seed: u64, rate: f64) -> [Vec<Vec<f32>>; 2] {
    let length = (0.45 * rate) as usize;
    let mut out = [vec![vec![0.0f64; length]; 2], vec![vec![0.0f64; length]; 2]];
    let top = 0.46 * rate;
    let tone = |hz: f64| db(curve(body.tone, hz));
    let mut add = |hz: f64, loss: f64, gains: [[f64; 2]; 2]| {
        let step = 1.0 / rate;
        let fade = (-loss * step).exp();
        let (sin, cos) = (TAU * hz * step).sin_cos();
        let last = ((9.0 / loss * rate) as usize).min(length);
        let first = 0.5 + 0.5 * rate / 48_000.0; // 頭の量を、サンプルレートによらず同じにする
        let (mut re, mut im) = (first, 0.0);
        for t in 0..last {
            for (side, gains) in out.iter_mut().zip(&gains) {
                side[0][t] += re * gains[0];
                side[1][t] += re * gains[1];
            }
            if t == 0 {
                (re, im) = (1.0, 0.0);
            }
            (re, im) = ((re * cos - im * sin) * fade, (re * sin + im * cos) * fade);
        }
    };
    for (i, &(hz, q, level)) in body.peaks.iter().enumerate() {
        let loss = PI * hz / q;
        let turn = 0.25 * (chance(seed * 977 + i as u64) - 0.5);
        let size = db(level) * 2.0 * loss / rate;
        add(
            hz,
            loss,
            [
                [size * (1.0 + turn), size * (1.0 - turn)],
                [size * (1.0 - turn), size * (1.0 + turn)],
            ],
        );
    }
    let (from, crowd, loss) = body.crowd;
    let (mut hz, mut i) = (from, 0u64);
    let far = 1.0 - body.direct;
    while hz < top.min(17_000.0) && crowd > 0.0 {
        let r = |j: u64| chance(seed * 0x1_0000_0000 + 0x100 + i * 8 + j);
        // 高い振動ほど間隔が開く。数を抑えても、重なり具合は変わらない
        let thin = (hz / 2500.0).max(1.0);
        let density = crowd / thin;
        let lose = PI * hz * loss * (0.75 + 0.5 * r(5));
        let size = tone(hz) * (8.0 * lose / density).sqrt() / rate * far.max(0.25);
        let apart = along(&[(200.0, 0.3), (700.0, 1.6), (2000.0, PI)], hz) * (2.0 * r(3) - 1.0);
        // 入れる場所の違いは、振動ごとにばらばら。そろっていると、中央の音の高い所だけが打ち消し合う
        let reach = (3.2 * (hz / 1000.0).sqrt()).min(PI);
        let size = size / (0.5 + 0.5 * reach.sin() / reach).sqrt();
        let wide = 2.0 * reach * (r(2) - 0.5);
        let gain = |place: f64, ear: f64| {
            (TAU * r(1) + place * 2.0 * wide).cos() * (TAU * r(4) + ear * apart).cos() * 2.0
        };
        add(
            hz,
            lose,
            [
                [size * gain(-0.5, -0.5), size * gain(0.5, -0.5)],
                [size * gain(-0.5, 0.5), size * gain(0.5, 0.5)],
            ],
        );
        hz += (0.35 + 1.3 * r(0)) / density;
        i += 1;
    }
    if body.direct > 0.0 {
        let near = early(tone, rate);
        for (t, x) in near.iter().enumerate() {
            let x = x * body.direct;
            for (o, side) in out.iter_mut().enumerate() {
                for (c, one) in side.iter_mut().enumerate() {
                    one[t] += x * if o == c { 1.12 } else { 0.86 };
                }
            }
        }
    }
    out.map(|side| {
        side.into_iter()
            .map(|one| {
                one.into_iter()
                    .enumerate()
                    .map(|(t, x)| (x * ((length - t) as f64 / length as f64 * 6.0).min(1.0)) as f32)
                    .collect()
            })
            .collect()
    })
}

/// 耳に届く強さ。胴の応答を 1/3 オクターブほどでならし、耳の感度を掛けたもの
pub struct Ear {
    size: Vec<f64>,
    step: f64,
    paths: [Vec<[f64; 2]>; 4], // 左の出口へ（左寄り・右寄りの入口から）、右の出口へ（同じ順）
    fine: Vec<f64>,
}
/// 音程を曲げたときの、鍵の音量の倍率。曲げた先の高さに合わせて、胴の打ち消し合いをならす
pub struct Even(Vec<f32>);
impl Even {
    const REACH: f32 = 12.0; // 半音。これより先は、端の値のまま
    const FINE: f32 = 4.0; // 半音あたりの数
    /// loud は、高さを何倍かにしたときに耳へ届く強さ
    pub fn new(loud: impl Fn(f64) -> f64) -> Even {
        let usual = loud(1.0);
        let end = (Self::REACH * Self::FINE) as i32;
        let gain = |i| {
            let ratio = (f64::from(i) / f64::from(12.0 * Self::FINE)).exp2();
            (usual / loud(ratio).max(1.0e-9)).clamp(0.1, 10.0) as f32
        };
        Even((-end..=end).map(gain).collect())
    }
    pub fn at(&self, bend: f32) -> f32 {
        let x = (bend.clamp(-Self::REACH, Self::REACH) + Self::REACH) * Self::FINE;
        let i = (x as usize).min(self.0.len() - 2);
        let u = x - i as f32;
        self.0[i] * (1.0 - u) + self.0[i + 1] * u
    }
    /// now を goal へ 5 ミリ秒ほどで寄せる。0 は鳴り始めで、すぐに合わせる
    pub fn follow(now: &mut f32, goal: f32, rate: f32) -> f32 {
        *now = if *now == 0.0 || (goal - *now).abs() < 1.0e-5 {
            goal
        } else {
            *now + (goal - *now) * (200.0 / rate)
        };
        *now
    }
}
impl Ear {
    pub fn new(sounds: &[Vec<Vec<f32>>; 2], rate: f64) -> Ear {
        let n = 16_384;
        let fft = Fft::new(n);
        let mut power = vec![0.0f64; n / 2 + 1];
        for sound in sounds.iter().flatten() {
            let (mut re, mut im) = (vec![0.0f32; n], vec![0.0f32; n]);
            for (a, b) in re.iter_mut().zip(sound) {
                *a = *b;
            }
            fft.run(&mut re, &mut im);
            for (p, (a, b)) in power.iter_mut().zip(re.iter().zip(&im)) {
                *p += f64::from(a * a + b * b) / 2.0;
            }
        }
        let mut sum = vec![0.0; power.len() + 1];
        for (i, p) in power.iter().enumerate() {
            sum[i + 1] = sum[i] + p;
        }
        let step = rate / n as f64;
        let size = (0..power.len())
            .map(|i| {
                let a = (i as f64 / 1.09) as usize;
                let b = ((i as f64 * 1.09) as usize + 1).min(power.len());
                let hz = (i as f64 * step).max(10.0);
                ((sum[b] - sum[a]) / (b - a) as f64).sqrt() * ear(hz)
            })
            .collect();
        let length = sounds[0][0].len().next_power_of_two();
        let fft = Fft::new(length);
        let mut paths = sounds.iter().flatten().map(|sound| {
            let (mut re, mut im) = (vec![0.0f32; length], vec![0.0f32; length]);
            re[..sound.len()].copy_from_slice(sound);
            fft.run(&mut re, &mut im);
            re.iter()
                .zip(&im)
                .take(length / 2 + 1)
                .map(|(a, b)| [f64::from(*a), f64::from(*b)])
                .collect()
        });
        Ear {
            size,
            step,
            paths: std::array::from_fn(|_| paths.next().unwrap_or_default()),
            fine: Vec::new(),
        }
    }
    /// 音を入れる場所を決めた耳。2 つの入口から入った音が、胴の中で強め合ったり打ち消し合ったりするところまで見る
    pub fn facing(&self, right: f64, rate: f64) -> Ear {
        let count = self.paths[0].len();
        let step = 0.5 * rate / (count - 1) as f64;
        let mut sum = vec![0.0; count + 1];
        for i in 0..count {
            let side = |a: [f64; 2], b: [f64; 2]| {
                let mix = |j: usize| (1.0 - right) * a[j] + right * b[j];
                mix(0).powi(2) + mix(1).powi(2)
            };
            let [a, b, c, d] = &self.paths;
            sum[i + 1] = sum[i] + side(a[i], b[i]) + side(c[i], d[i]);
        }
        let fine = (0..count)
            .map(|i| {
                // ビブラートと音程のゆれで動く幅。およそ ±17 セント
                let a = (i as f64 / 1.01) as usize;
                let b = ((i as f64 * 1.01) as usize + 1).min(count);
                ((sum[b] - sum[a]) / (b - a) as f64).sqrt() * ear((i as f64 * step).max(10.0))
            })
            .collect();
        Ear {
            size: self.size.clone(),
            step: self.step,
            paths: Default::default(),
            fine,
        }
    }
    /// 鍵の音量をそろえるための、耳に届く強さ
    pub fn exact(&self, hz: f64) -> f64 {
        let i = hz / self.step * self.fine.len() as f64 / self.size.len() as f64;
        self.fine.get(i as usize).copied().unwrap_or(0.0)
    }
    pub fn at(&self, hz: f64) -> f64 {
        self.size
            .get((hz / self.step) as usize)
            .copied()
            .unwrap_or(0.0)
    }
}
/// 耳の感度。大きめの音量で聴く前提で、A 特性の低音側をなだらかにしたもの
fn ear(hz: f64) -> f64 {
    let f = hz * hz;
    let a = 12194.0f64.powi(2) * f * f
        / ((f + 20.6f64.powi(2))
            * ((f + 107.7f64.powi(2)) * (f + 737.9f64.powi(2))).sqrt()
            * (f + 12194.0f64.powi(2)));
    (a * 1.2589).powf(0.45)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{family::*, set::PLAIN};
    /// 中央から入れた音の大きさが、設計の折れ線に合っている
    #[test]
    fn follows_the_curve() {
        for (name, body) in [
            ("guitar", GUITAR),
            ("drumhead", DRUMHEAD),
            ("plain", PLAIN),
            ("amp", AMP),
        ] {
            let shape = sounds(&body, 5, 48_000.0);
            let n = 65_536;
            let fft = Fft::new(n);
            let (mut re, mut im) = (vec![0.0f32; n], vec![0.0f32; n]);
            for (t, x) in re.iter_mut().enumerate().take(shape[0][0].len()) {
                *x = 0.5 * (shape[0][0][t] + shape[0][1][t]);
            }
            fft.run(&mut re, &mut im);
            for hz in [500.0f64, 1000.0, 2000.0, 4000.0] {
                let at = |f: f64| (f * n as f64 / 48_000.0) as usize;
                let (a, b) = (at(hz / 1.4), at(hz * 1.4)); // 山と谷があるので、広めにならす
                let power = (a..b)
                    .map(|i| f64::from(re[i] * re[i] + im[i] * im[i]))
                    .sum::<f64>()
                    / (b - a) as f64;
                let got = 10.0 * power.log10();
                let want = curve(body.tone, hz);
                assert!(
                    (got - want).abs() < 4.0,
                    "{name} {hz} Hz: {got:.1} dB, 設計 {want:.1} dB"
                );
            }
        }
    }
}
