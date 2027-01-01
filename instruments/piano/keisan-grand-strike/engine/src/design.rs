//! 響板・部屋・弦を、式から設計する
use crate::keys::{Key, along, chance};
use std::f64::consts::{PI, TAU};

pub const ZONES: usize = 5; // 駒の上で、響板に力を入れる場所の数
pub const LANES: usize = 8;

fn db(x: f64) -> f64 {
    10.0_f64.powf(x / 20.0)
}

/// 響板の振動の 1 つ
struct Mode {
    hz: f64,
    loss: f64, // 1/s
    wave: f64, // 駒に沿った波の数
    turn: f64,
    ears: [f64; 2],
}
impl Mode {
    fn shape(&self, place: f64) -> f64 {
        (self.wave * place + self.turn).cos() * 2.0_f64.sqrt()
    }
}
pub struct Board(Vec<Mode>);

const DENSITY: f64 = 0.05; // 1 Hz あたりのモードの数

impl Board {
    /// seed で、振動の高さと形の並びが変わる
    pub fn new(seed: u64) -> Board {
        let (mut modes, mut hz, mut i) = (Vec::new(), 48.0_f64, 0);
        while hz < 17_000.0 {
            let r = |j: u64| chance(0x50_0000 + seed * 0x100_0000 + i * 16 + j);
            let bend = TAU / (0.25 * (1000.0 / hz).sqrt()); // 響板を曲がって進む波
            let turn = TAU * r(2);
            // 低い音は左右の耳で同じ、高い音ほど別々に聞こえる
            let apart = along(
                &[(120.0, 0.3), (300.0, 1.4), (700.0, 2.6), (1500.0, PI)],
                hz,
            ) * (2.0 * r(3) - 1.0);
            let ear = TAU * r(4);
            modes.push(Mode {
                hz,
                loss: PI
                    * hz
                    * along(
                        &[
                            (60.0, 0.036),
                            (300.0, 0.027),
                            (2000.0, 0.029),
                            (8000.0, 0.032),
                        ],
                        hz,
                    ),
                wave: bend * 1.4 * (0.5 * PI * r(1)).cos(),
                turn,
                ears: [
                    (ear - apart / 2.0).cos() * 2.0_f64.sqrt(),
                    (ear + apart / 2.0).cos() * 2.0_f64.sqrt(),
                ],
            });
            hz += (0.35 + 1.3 * r(0)) / DENSITY;
            i += 1;
        }
        Board(modes)
    }
    /// 駒の動きやすさ。平均を 1 とした複素数
    fn give(&self, place: f64, hz: f64) -> [f64; 2] {
        let w = TAU * hz;
        let mut sum = [0.0; 2];
        for m in &self.0 {
            let wm = TAU * m.hz;
            let (a, b) = (wm * wm - w * w, 2.0 * m.loss * w);
            let size = m.shape(place).powi(2) / (a * a + b * b);
            sum[0] += size * w * b;
            sum[1] += size * w * a;
        }
        let mean = PI / 2.0 * DENSITY / TAU;
        [sum[0] / mean, sum[1] / mean]
    }
    /// 駒のある場所に力を入れたときに、左右のマイクに届く音
    pub fn sounds(&self, rate: f64) -> [Vec<Vec<f32>>; 2] {
        let tone = |hz: f64| {
            db(-4.0 * ((hz / 1000.0).ln() / 1.4).clamp(0.0, 1.0)
                + along(
                    &[
                        (3.4, -34.0),
                        (4.1, -15.0),
                        (4.6, -6.0),
                        (5.2, 0.0),
                        (6.6, 0.0),
                        (7.3, 3.0),
                        (8.0, 5.5),
                        (8.7, 5.0),
                        (9.2, 0.0),
                        (9.6, -10.0),
                    ],
                    hz.ln(),
                ))
        };
        let mut sounds = [
            vec![vec![0.0f64; (0.55 * rate) as usize]; ZONES],
            vec![vec![0.0f64; (0.55 * rate) as usize]; ZONES],
        ];
        for m in &self.0 {
            if m.hz > 0.47 * rate {
                break;
            }
            // そろって届く分は、重なるモードの数だけ強まるので、その分を割り戻す
            let same = 0.45_f64;
            let apart = (1.0 - same * same).sqrt();
            let same = same / (DENSITY * m.loss / 2.0).sqrt().max(1.0);
            let size = tone(m.hz) * (8.0 * m.loss / DENSITY).sqrt() / rate;
            let step = 1.0 / rate;
            let fade = (-m.loss * step).exp();
            let (sin, cos) = (TAU * m.hz * step).sin_cos();
            let last = ((9.0 / m.loss * rate) as usize).min(sounds[0][0].len());
            let gains: Vec<[f64; 2]> = (0..ZONES)
                .map(|z| {
                    let place = z as f64 / (ZONES - 1) as f64;
                    let pan = PI / 4.0 + 0.22 * (2.0 * place - 1.0);
                    // 半分はそろって届く音、半分は響板のあちこちから届く音
                    let size = size * 2.0_f64.sqrt();
                    [0, 1].map(|c| {
                        size * (same + apart * m.shape(place) * m.ears[c])
                            * [pan.cos(), pan.sin()][c]
                    })
                })
                .collect();
            let (mut re, mut im) = (1.0, 0.0);
            // 頭の 1 サンプルは、時間の刻みが細かいほど小さく数えられる。48 kHz のときの量にそろえる
            let first = 0.5 + 0.5 * rate / 48_000.0;
            for (z, g) in gains.iter().enumerate() {
                sounds[0][z][0] += (first - 1.0) * g[0];
                sounds[1][z][0] += (first - 1.0) * g[1];
            }
            for t in 0..last {
                for (z, g) in gains.iter().enumerate() {
                    sounds[0][z][t] += re * g[0];
                    sounds[1][z][t] += re * g[1];
                }
                (re, im) = ((re * cos - im * sin) * fade, (re * sin + im * cos) * fade);
            }
        }
        // 大屋根と、側板・前框。響板の揺れが木を伝わって鳴らし、それぞれの板が音を出す
        let mut panel = |from: f64,
                         to: f64,
                         dense: f64,
                         loss: &dyn Fn(f64) -> f64,
                         level: f64,
                         late: f64,
                         seed: u64| {
            let (mut hz, mut i) = (from, 0u64);
            while hz < to {
                let r = |j: u64| chance(seed + i * 16 + j);
                let fall = loss(hz);
                let size = level * tone(hz.max(90.0)) * (8.0 * fall / dense).sqrt() / rate;
                let (sin, cos) = (TAU * hz / rate).sin_cos();
                let fade = (-fall / rate).exp();
                for z in 0..ZONES {
                    let place = z as f64 / (ZONES - 1) as f64;
                    let shape = (r(1) * 9.0 * (hz / 400.0).sqrt() * place + TAU * r(2)).cos();
                    for c in 0..2 {
                        let g = size
                            * shape
                            * (TAU * r(4) + c as f64 * (0.4 + 2.4 * (hz / 1500.0).min(1.0)) * r(5))
                                .cos()
                            * 2.0;
                        let start = ((late + 0.0009 * r(6)) * rate) as usize;
                        let (mut re, mut im) = (0.0, 1.0); // 木を伝わってから動き出す
                        let end = (start + (8.0 / fall * rate) as usize).min(sounds[c][z].len());
                        for x in &mut sounds[c][z][start..end] {
                            *x += im * g;
                            (re, im) = ((re * cos - im * sin) * fade, (re * sin + im * cos) * fade);
                        }
                    }
                }
                hz += (0.35 + 1.3 * r(0)) / dense;
                i += 1;
            }
        };
        panel(
            38.0,
            5200.0,
            0.06,
            &|hz| PI * hz * 0.022 + 4.0,
            db(-15.0),
            0.0011,
            0xA1_0000,
        );
        panel(
            70.0,
            1400.0,
            0.04,
            &|hz| PI * hz * 0.016 + 5.0,
            db(-17.0),
            0.0004,
            0xB2_0000,
        );
        // 大屋根の裏での反射。面が広いので、少し散って届く
        for c in 0..2 {
            for z in 0..ZONES {
                let dry = sounds[c][z].clone();
                for j in 0..5u64 {
                    let r =
                        |k: u64| chance(0xC3_0000 + (c as u64 * 50 + z as u64 * 10 + j) * 8 + k);
                    let late = ((0.0013 + 0.0019 * r(0)) * rate) as usize;
                    let g = 0.13 * (0.6 + 0.8 * r(1));
                    let mut soft = 0.0;
                    for t in late..dry.len() {
                        soft += 0.45 * (dry[t - late] - soft);
                        sounds[c][z][t] += g * soft;
                    }
                }
            }
        }
        let end = sounds[0][0].len();
        sounds.map(|side| {
            side.into_iter()
                .map(|one| {
                    one.into_iter()
                        .enumerate()
                        .map(|(t, x)| (x * ((end - t) as f64 / end as f64 * 8.0).min(1.0)) as f32)
                        .collect()
                })
                .collect()
        })
    }
}

/// 小さなホールの響き。はじめの反射と、高い音ほど早く消える残り
pub fn room(rate: f64) -> [Vec<Vec<f32>>; 2] {
    let length = (1.9 * rate) as usize;
    let make = |out: usize, from: usize| -> Vec<f32> {
        let mut sound = vec![0.0f64; length];
        let bands = [90.0, 180.0, 360.0, 720.0, 1440.0, 2880.0, 5760.0, 11520.0];
        for (b, &hz) in bands.iter().enumerate() {
            // サンプルレートの半分に近い帯域は作れない
            if hz > 0.45 * rate {
                break;
            }
            let last = along(
                &[(0.0, 1.7), (3.0, 1.6), (5.0, 1.25), (7.0, 0.65)],
                b as f64,
            ); // 60 dB 下がる秒数
            let w = TAU * hz / rate;
            let q = 1.1;
            let (alpha, cos) = (w.sin() / (2.0 * q), w.cos());
            let (a0, a1, a2) = (1.0 + alpha, -2.0 * cos, 1.0 - alpha);
            let (mut x1, mut x2, mut y1, mut y2) = (0.0, 0.0, 0.0, 0.0);
            let level = db(along(
                &[(0.0, -5.0), (2.0, 0.0), (4.0, 0.0), (7.0, -7.0)],
                b as f64,
            )) / (hz * PI / q / rate).sqrt();
            // 低い音の響きは、左右の耳でほぼ同じになる
            let near = along(
                &[(90.0, 0.97), (180.0, 0.85), (360.0, 0.4), (720.0, 0.0)],
                hz,
            );
            for (t, sound) in sound.iter_mut().enumerate() {
                let noise = |who: usize| {
                    2.0 * chance((who as u64) << 40 | (b as u64) << 32 | t as u64) - 1.0
                };
                let x = near * noise(8) + (1.0 - near * near).sqrt() * noise(out * 2 + from);
                let y = (alpha * (x - x2) - a1 * y1 - a2 * y2) / a0;
                (x2, x1, y2, y1) = (x1, x, y1, y);
                let s = t as f64 / rate;
                let rise = ((s - 0.012) / 0.035).clamp(0.0, 1.0);
                *sound += y * level * rise * (-6.908 * s / last).exp();
            }
        }
        let same = if out == from { 1.0 } else { 0.55 };
        let mut sound: Vec<f64> = sound
            .into_iter()
            .map(|x| x * same * 0.014 * (48_000.0 / rate))
            .collect();
        // ふた、床、壁からの反射
        for j in 0..9u64 {
            let r = |k: u64| chance(0x900_0000 + from as u64 * 1000 + j * 8 + k);
            let ms = 2.5
                + 5.2 * j as f64
                + 4.0 * r(0)
                + if out == from { 0.0 } else { 0.35 + 1.1 * r(2) };
            let at = ms * 0.001 * rate;
            let size = same * 0.30 * (-(ms) / 19.0).exp();
            // 反射ごとに高い音が減るので、少し幅のある形にする
            let wide = (0.00006 + 0.0000035 * ms) * rate;
            for t in (at - 4.0 * wide) as usize..(at + 4.0 * wide) as usize + 1 {
                let u = (t as f64 - at) / wide;
                sound[t] += size * (-0.5 * u * u).exp() / (wide * TAU.sqrt());
            }
        }
        let end = length as f64;
        sound
            .iter()
            .enumerate()
            .map(|(t, x)| (x * ((end - t as f64) / end * 6.0).min(1.0)) as f32)
            .collect()
    };
    [vec![make(0, 0), make(0, 1)], vec![make(1, 0), make(1, 1)]]
}

/// 振動 LANES 個のまとまり
#[derive(Clone, Default)]
pub struct Group {
    pub turn: [[f32; LANES]; 2],
    pub gain: [[f32; LANES]; 2],
    pub here: [[f32; LANES]; 2], // 打たれる場所の揺れ（m）
    pub swell: [f32; LANES],     // 揺れが弦を伸ばす量
    pub spin: [f32; LANES],      // 1 サンプルで進む角度
    pub damp: [f32; LANES],      // ダンパーが触れたときに増える減り方（1 サンプルあたり）
    pub now: [[f32; LANES]; 2],
    pub alive: bool,
}
impl Group {
    pub fn pack(rows: &[[f64; 9]]) -> Vec<Group> {
        rows.chunks(LANES)
            .map(|rows| {
                let mut group = Group::default();
                for (i, r) in rows.iter().enumerate() {
                    group.turn[0][i] = r[0] as f32;
                    group.turn[1][i] = r[1] as f32;
                    group.gain[0][i] = r[2] as f32;
                    group.gain[1][i] = r[3] as f32;
                    group.damp[i] = r[4] as f32;
                    group.here[0][i] = r[5] as f32;
                    group.here[1][i] = r[6] as f32;
                    group.swell[i] = r[7] as f32;
                    group.spin[i] = r[8] as f32;
                }
                group
            })
            .collect()
    }
}

type C = [f64; 2];
fn mul(a: C, b: C) -> C {
    [a[0] * b[0] - a[1] * b[1], a[0] * b[1] + a[1] * b[0]]
}
fn add(a: C, b: C) -> C {
    [a[0] + b[0], a[1] + b[1]]
}
fn sub(a: C, b: C) -> C {
    [a[0] - b[0], a[1] - b[1]]
}
fn div(a: C, b: C) -> C {
    let d = b[0] * b[0] + b[1] * b[1];
    [
        (a[0] * b[0] + a[1] * b[1]) / d,
        (a[1] * b[0] - a[0] * b[1]) / d,
    ]
}

/// 駒でつながった弦の束の振動。返すのは（基準からの速さ、強さ）
fn choir(alone: &[C], pull: C, struck: &[f64]) -> Vec<(C, C)> {
    let count = alone.len();
    let without = |s: C, skip: usize| {
        (0..count)
            .filter(|&k| k != skip)
            .fold([1.0, 0.0], |p, k| mul(p, sub(s, alone[k])))
    };
    let whole = |s: C| {
        let all = alone.iter().fold([1.0, 0.0], |p, &d| mul(p, sub(s, d)));
        (0..count).fold(all, |p, j| add(p, mul(pull, without(s, j))))
    };
    let mut roots: Vec<C> = (0..count)
        .map(|j| {
            add(
                alone[j],
                [-0.3 * j as f64 * pull[0] - 0.01, 0.07 * (j as f64 + 1.0)],
            )
        })
        .collect();
    for _ in 0..200 {
        for j in 0..count {
            let under = (0..count)
                .filter(|&k| k != j)
                .fold([1.0, 0.0], |p, k| mul(p, sub(roots[j], roots[k])));
            roots[j] = sub(roots[j], div(whole(roots[j]), under));
        }
    }
    (0..count)
        .map(|j| {
            let top = (0..count).fold([0.0; 2], |p, k| {
                let w = without(roots[j], k);
                add(p, [w[0] * struck[k], w[1] * struck[k]])
            });
            let under = (0..count)
                .filter(|&k| k != j)
                .fold([1.0, 0.0], |p, k| mul(p, sub(roots[j], roots[k])));
            (roots[j], div(top, under))
        })
        .collect()
}

/// 駒の向こうと、弦の手前側に残る短い弦（アリコート）。いつも自由に揺れる
pub fn short(number: usize, key: &Key, rate: f64) -> Vec<Group> {
    let dice = |j: u64| 2.0 * chance(0xD4_0000 + number as u64 * 64 + j) - 1.0;
    let fade = along(
        &[
            (50.0, 0.0),
            (62.0, 0.6),
            (72.0, 1.0),
            (100.0, 1.0),
            (108.0, 0.7),
        ],
        number as f64,
    );
    let mut rows = Vec::new();
    for (i, (ratio, size)) in [
        (2.0, 1.0),
        (2.0, 0.9),
        (2.0, 0.8),
        (4.0, 0.5),
        (4.0, 0.4),
        (3.0, 0.35),
        (3.0, 0.3),
    ]
    .into_iter()
    .enumerate()
    {
        let hz = key.hz * ratio * (1.0 + 0.0035 * dice(i as u64) + 0.001);
        if hz > (0.44 * rate).min(13_000.0) {
            continue;
        }
        // 弦の中と空気で失う分に、金具に乗る所で擦れて失う分を足す
        let loss = (0.5 + 0.21 * hz / 1000.0 + 0.3 * (hz / 1000.0).powi(2) + 0.0011 * hz) + 1.5;
        let (s, c) = (TAU * hz / rate).sin_cos();
        let f = (-loss / rate).exp();
        rows.push([
            f * c,
            f * s,
            size * fade * 2.2 / rate,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            TAU * hz / rate,
        ]);
    }
    if fade > 0.0 {
        Group::pack(&rows)
    } else {
        Vec::new()
    }
}
/// 棚板。鍵の底が当たると鳴る板の振動
pub fn bed(rate: f64) -> Vec<Group> {
    let rows: Vec<_> = [
        (58.0, 1.0),
        (91.0, 0.8),
        (127.0, 0.9),
        (176.0, 0.6),
        (233.0, 0.5),
        (318.0, 0.35),
        (452.0, 0.22),
        (690.0, 0.12),
    ]
    .into_iter()
    .map(|(hz, size)| {
        let (s, c) = (TAU * hz / rate).sin_cos();
        let f = (-(18.0 + 0.16 * hz) / rate).exp();
        [
            f * c,
            f * s,
            0.0,
            size * TAU * hz / rate,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
        ]
    })
    .collect();
    Group::pack(&rows)
}

/// 1 つの鍵の弦：打たれて鳴る振動と、ほかの弦につられて鳴る振動
/// leak は、弦から響板へ逃げる速さの倍率
pub fn strings(
    number: usize,
    key: &Key,
    board: &Board,
    leak: f64,
    rate: f64,
) -> (Vec<Group>, Vec<Group>) {
    let step = 1.0 / rate;
    let (mut struck, mut moved) = (Vec::new(), Vec::new());
    // 調律のわずかなずれ（セント）
    let dice = |j: u64| 2.0 * chance(0x77_0000 + number as u64 * 64 + j) - 1.0;
    let wide = along(
        &[(29.0, 0.4), (60.0, 0.53), (84.0, 0.8), (108.0, 1.2)],
        number as f64,
    );
    let tune: Vec<f64> = match key.strings {
        1 => vec![0.0],
        2 => vec![-wide * (0.7 + 0.3 * dice(0)), wide * (0.7 + 0.3 * dice(1))],
        _ => vec![
            -wide * (0.8 + 0.4 * dice(0)),
            wide * 0.35 * dice(1),
            wide * (0.8 + 0.4 * dice(2)),
        ],
    };
    let share: Vec<f64> = (0..key.strings)
        .map(|j| (1.0 + 0.12 * dice(8 + j as u64)) / key.strings as f64)
        .collect();
    let spot = 0.09 + 0.02 * dice(20); // ダンパーが触れる場所
    for n in 1..200 {
        let hz = key.partial(n);
        if hz > (0.45 * rate).min(15_500.0) {
            break;
        }
        let k = hz / 1000.0;
        let inside = key.rest + (0.21 * k + 0.39 * k * k);
        let give = board.give(key.place, hz);
        let slope = (1200.0 / hz).min(1.0).powf(0.6);
        // 山と谷を少しならす。そのままだと、特定の音だけがすぐ消える
        let fall = leak * key.fall * slope;
        let real = 1.2 * fall * (0.45 + 0.55 * give[0].max(0.0).powf(0.7)).min(1.6);
        let pull = [real, fall * give[1].clamp(-1.5, 1.5) * 0.6];
        let alone: Vec<C> = tune
            .iter()
            .map(|c| [-inside, TAU * hz * ((c / 1200.0).exp2() - 1.0)])
            .collect();
        let size = 4.0 * key.hz * key.catch(n) * if n % 2 == 0 { 1.0 } else { -1.0 } * step;
        let touch = (PI * n as f64 * spot).sin().powi(2);
        let grip = along(
            &[(21.0, 13.0), (40.0, 20.0), (60.0, 42.0), (89.0, 70.0)],
            number as f64,
        );
        let damp = if key.damped {
            grip * (0.25 + 1.5 * touch) * (1.0 + 0.5 * k) * step
        } else {
            0.0
        };
        let many = key.strings as f64;
        let give = key.catch(n) * step / (key.wave / (4.0 * key.hz) * TAU * hz * many); // 1 N を 1 サンプル加えたときの揺れの大きさ
        let bend = PI * n as f64 / key.length;
        let mut push = |speed: C, strength: C, real: bool| {
            let w = TAU * hz + speed[1];
            let fade = (speed[0].min(-0.02) * step).exp();
            let (sin, cos) = (w * step).sin_cos();
            // 出るのは Im(強さ × 振動)
            struck.push([
                fade * cos,
                fade * sin,
                size * strength[1],
                size * strength[0],
                damp,
                if real {
                    give * key.catch(n) * strength[1]
                } else {
                    0.0
                },
                if real {
                    give * key.catch(n) * strength[0]
                } else {
                    0.0
                },
                if real {
                    (give * bend).powi(2) / 8.0 * (strength[0].powi(2) + strength[1].powi(2))
                } else {
                    0.0
                },
                w * step,
            ]);
        };
        for (speed, strength) in choir(&alone, pull, &share) {
            push(speed, strength, true);
        }
        if key.strings < 3 {
            // 響板と平行な向きの揺れ。ゆっくり消える
            let side = 0.13
                * if chance(0x99_0000 + (number * 256 + n) as u64) < 0.5 {
                    -1.0
                } else {
                    1.0
                };
            push(
                [-inside - 0.12 * real, TAU * hz * 0.00009],
                [side, 0.0],
                false,
            );
        }
        if n <= 10 && hz < 3600.0 {
            let fade = ((-inside - real) * step).exp();
            let (sin, cos) = ((TAU * hz - pull[1]) * step).sin_cos();
            moved.push([
                fade * cos,
                fade * sin,
                2.0 * real * key.strings as f64 * step,
                0.0,
                damp,
                0.0,
                0.0,
                0.0,
                0.0,
            ]);
        }
    }
    (Group::pack(&struck), Group::pack(&moved))
}
