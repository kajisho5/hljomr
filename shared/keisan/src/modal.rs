//! 弾いた弦と、打った板・棒・膜。たくさんの減っていく振動を足す
use crate::body::{Ear, Even, curve, db};
use crate::set::{Pluck, Shape, Strike};
use grand_engine::keys::chance;
use std::f64::consts::{PI, TAU};

pub const LANES: usize = 8;
const BANDS: usize = 6; // あとから育つ高い音の、帯域の数

/// 振動 LANES 個のまとまり
#[derive(Clone, Default)]
pub struct Group {
    turn: [[f32; LANES]; 2],
    gain: [[f32; LANES]; 2],
    loss: [f32; LANES],
    angle: [f32; LANES],
    near: [f32; LANES], // 駒のそばでの揺れやすさ（さわり）
    now: [[f32; LANES]; 2],
    side: usize, // 出す側。0 は両方、1 は左寄り、2 は右寄り
    band: usize,
    alive: bool,
}
/// 1 つの振動
#[derive(Clone, Copy)]
pub struct Row {
    pub hz: f64,
    pub loss: f64, // 1/s
    pub gain: f64,
    pub sine: bool, // 打たれた瞬間に 0 から始まる
    pub near: f64,
}
impl Group {
    pub fn pack(rows: &[Row], rate: f64, spread: bool) -> Vec<Group> {
        rows.chunks(LANES)
            .enumerate()
            .map(|(k, rows)| {
                let mut group = Group {
                    side: if spread { 1 + k % 2 } else { 0 },
                    ..Group::default()
                };
                for (i, r) in rows.iter().enumerate() {
                    let fade = (-r.loss / rate).exp();
                    let (s, c) = (TAU * r.hz / rate).sin_cos();
                    group.turn[0][i] = (c * fade) as f32;
                    group.turn[1][i] = (s * fade) as f32;
                    group.gain[usize::from(r.sine)][i] = r.gain as f32;
                    group.loss[i] = (r.loss / rate) as f32;
                    group.angle[i] = (TAU * r.hz / rate) as f32;
                    group.near[i] = r.near as f32;
                }
                let hz = rows.iter().map(|r| r.hz).sum::<f64>() / rows.len() as f64;
                group.band = ((hz / 500.0).max(1.0).log2() as usize).min(BANDS - 1);
                group
            })
            .collect()
    }
    fn quiet(&mut self) {
        self.now = Default::default();
        self.alive = false;
    }
}

/// まとめて進める。bend は高さの比 −1、drain は減り方の足し引き、fade は全体の倍率
pub fn run(
    groups: &mut [Group],
    x: &[f32],
    (bend, drain, fade): (f32, f32, f32),
    y: &mut [[f32; 32]; 3],
) {
    let n = x.len().min(32);
    let mut lanes = [[[0.0f32; LANES]; 32]; 3];
    for group in groups.iter_mut().filter(|group| group.alive) {
        let (mut c, mut s) = (group.turn[0], group.turn[1]);
        if bend != 0.0 || drain != 0.0 || fade != 1.0 {
            for i in 0..LANES {
                let a = group.angle[i] * bend;
                let (ds, dc) = (
                    a - a * a * a / 6.0,
                    1.0 - a * a / 2.0 + a * a * a * a / 24.0,
                );
                let k = (1.0 - drain * group.loss[i]).clamp(0.0, 1.0 + group.loss[i]) * fade;
                (c[i], s[i]) = ((c[i] * dc - s[i] * ds) * k, (s[i] * dc + c[i] * ds) * k);
            }
        }
        let [mut re, mut im] = group.now;
        let [gr, gi] = group.gain;
        let lanes = &mut lanes[group.side];
        for (x, lanes) in x[..n].iter().zip(lanes.iter_mut()) {
            for i in 0..LANES {
                let (a, b) = (re[i] * c[i] - im[i] * s[i] + x, re[i] * s[i] + im[i] * c[i]);
                (re[i], im[i]) = (a, b);
                lanes[i] += a * gr[i] + b * gi[i];
            }
        }
        group.now = [re, im];
    }
    for (y, lanes) in y.iter_mut().zip(&lanes) {
        for (y, lanes) in y[..n].iter_mut().zip(lanes) {
            *y += lanes.iter().sum::<f32>();
        }
    }
}
/// 聞こえなくなったまとまりを止める。残っていれば true
pub fn sweep(groups: &mut [Group], quiet: f32) -> bool {
    let mut any = false;
    for group in groups.iter_mut().filter(|group| group.alive) {
        let most = (0..LANES).fold(0.0f32, |most, i| {
            most.max(
                (group.now[0][i].abs() + group.now[1][i].abs())
                    * (group.gain[0][i].abs() + group.gain[1][i].abs()),
            )
        });
        if most < quiet {
            group.quiet();
        } else {
            any = true;
        }
    }
    any
}

/// はじめの m サンプルだけ fade を掛けて揺らす。触れて弱めている間に使う
fn touched(
    groups: &mut [Group],
    x: &[f32],
    (ratio, ring, calm): (f32, f32, f32),
    (m, fade): (usize, f32),
    y: &mut [[f32; 32]; 3],
) {
    if m > 0 {
        run(groups, &x[..m], (ratio, ring, calm * fade), y);
    }
    if m < x.len() {
        let mut late = [[0.0f32; 32]; 3];
        run(groups, &x[m..], (ratio, ring, calm), &mut late);
        for (y, late) in y.iter_mut().zip(&late) {
            for (y, late) in y[m..x.len()].iter_mut().zip(late) {
                *y += late;
            }
        }
    }
}

/// 触れている力。山なりで、面積は 1
#[derive(Clone, Copy, Default)]
struct Push {
    at: f32,
    wait: usize,
    length: f32,
    size: f32,
}
impl Push {
    fn next(&mut self) -> f32 {
        if self.size == 0.0 {
            return 0.0;
        }
        if self.wait > 0 {
            self.wait -= 1;
            return 0.0;
        }
        // 1 サンプルより短い力も、同じ面積で入る
        let inside = |t: f32| {
            let u = (t / self.length).clamp(0.0, 1.0);
            u - (std::f32::consts::TAU * u).sin() / std::f32::consts::TAU
        };
        let x = (inside(self.at + 1.0) - inside(self.at)) * self.size;
        self.at += 1.0;
        if self.at >= self.length {
            self.size = 0.0;
        }
        x
    }
}

#[derive(Clone, Copy)]
enum Pickup {
    None,
    Rod(f32, f32), // 磁石の中心からのずれ、振れの大きさ
}

pub struct Course {
    groups: Vec<Group>,
    level: f32,
    lift: f32, // 鍵の音量をそろえた分。打つ雑音と響き線にも掛けて、音との割合を変えない
    even: (Even, f32), // 音程を曲げたときの倍率と、いまの値
    damper: f32,
    pace: f32, // 48 kHz のときの 1 サンプルが、いまの何サンプルにあたるか
    push: [Push; 3],
    touch: (f64, f64), // 触れている秒。弱いとき、強いとき
    land: f32,         // 打ち直しで触れたときに残る割合
    fading: usize,
    fade: f32,
    glide: f32,
    heat: f32,
    whole: f32, // いちばん強く打ったときの heat の目安
    pickup: Pickup,
    last: f32,
    sawari: (f32, f32),
    knock: [f32; 4], // 大きさ、フィルターの記憶 2 つ、残り方
    knock_set: (f32, f32, f32),
    wires: [f32; 4],
    wires_set: (f32, f32, f32),
    grow: [f32; BANDS],
    grow_set: (f32, f32),
    grown: [f32; BANDS],
    growing: bool,
    high: f32, // 張りで上がっている高さ（半音）
    seed: u32,
    pub slowest: f64, // いちばん長く残る揺れの減り方 1/s
    dice: [u32; 3],   // 育つ力、響き線、当たる音。別々に進めるので、区切り方で並びが変わらない
    pub place: f32,
    pub on: bool,
    pub held: bool,
    pub closed: bool,
}

fn bessel(m: usize, x: f64) -> f64 {
    // 積分の形で求める
    let n = 200;
    (0..n)
        .map(|i| {
            let t = PI * (i as f64 + 0.5) / n as f64;
            (m as f64 * t - x * t.sin()).cos()
        })
        .sum::<f64>()
        / n as f64
}
/// 膜の振動：m（分かれ方）と、ベッセル関数の零点。小さい順に top まで
pub fn zeros(top: f64) -> Vec<(usize, f64)> {
    let mut all = Vec::new();
    for m in 0..top as usize {
        // 近似で求めた場所から、はさみうちで正しくする
        let k = m as f64;
        let first = if m == 0 {
            2.4
        } else {
            k + 1.8558 * k.cbrt() + 1.033 / k.cbrt()
        };
        let mut at = first - 0.4;
        while at < top {
            let (mut a, mut b) = (at, at + 0.05);
            while bessel(m, a) * bessel(m, b) > 0.0 {
                (a, b) = (b, b + 0.05);
            }
            for _ in 0..20 {
                let c = (a + b) / 2.0;
                if bessel(m, a) * bessel(m, c) > 0.0 {
                    a = c
                } else {
                    b = c
                }
            }
            if a < top {
                all.push((m, a));
            }
            at = b + 2.5;
        }
    }
    all.sort_by(|x, y| x.1.total_cmp(&y.1));
    all
}

/// 強さ v（0〜1）の打撃が、周波数 hz の振動に入る割合
fn soft(hz: f64, seconds: f64) -> f64 {
    let x = hz * seconds;
    if x < 0.01 {
        1.0
    } else if (x - 1.0).abs() < 1.0e-3 {
        0.5
    } else {
        ((PI * x).sin() / (PI * x * (1.0 - x * x)))
            .abs()
            .max(0.02 / (1.0 + x * x))
    }
}

struct Plan {
    rows: Vec<Row>,
    touch: (f64, f64),
}

impl Course {
    pub fn pluck(p: &Pluck, base: u8, key: u8, ear: &Ear, seed: u64, rate: f64) -> Course {
        let octave = (f64::from(key) - f64::from(base)) / 12.0;
        let hz0 = 440.0 * ((f64::from(key) - 69.0) / 12.0).exp2();
        let slow = (octave * p.lean).exp2();
        let dice = |j: u64| 2.0 * chance(seed * 131_071 + u64::from(key) * 512 + j) - 1.0;
        let stiff = p.stiff * (octave * 1.6).exp2();
        let point = (p.point * (1.0 + 0.06 * dice(0))).min(0.5);
        let mut rows = Vec::new();
        for (s, &(tune, strong)) in p.strings.iter().enumerate() {
            let root = hz0 * (tune / 12.0).exp2();
            for n in 1..160 {
                let k = n as f64;
                let hz = root * k * ((1.0 + stiff * k * k) / (1.0 + stiff)).sqrt();
                if hz > (0.44 * rate).min(14_000.0) {
                    break;
                }
                let f = hz / 1000.0;
                let loss = (p.fade[0] + p.fade[1] * f + p.fade[2] * f * f) * slow;
                let wide = PI * k * p.width;
                let mut gain = (PI * k * point).sin() / k
                    * if wide < 0.01 {
                        1.0
                    } else {
                        wide.sin().abs().max(0.03) / wide
                    };
                if p.pickup > 0.0 {
                    // ピックアップは、弦のその場所の速さを拾う
                    gain *= (PI * k * p.pickup).sin() * 2.0;
                }
                let near = (PI * k * 0.012).sin() / k;
                // 共鳴の山にいる音は、早く逃げる
                let uneven = (p.uneven * dice(16 + (s * 160 + n) as u64)).exp();
                rows.push(Row {
                    hz,
                    loss: loss * uneven,
                    gain: gain * strong,
                    sine: false,
                    near,
                });
                if p.side.0 > 0.0 && n < 40 {
                    rows.push(Row {
                        hz: hz * (1.0 + 0.0002 * dice(3000 + n as u64))
                            + 0.12 * dice(4000 + n as u64),
                        loss: loss * p.side.1,
                        gain: gain
                            * strong
                            * p.side.0
                            * if dice(5000 + (s * 160 + n) as u64) > 0.0 {
                                1.0
                            } else {
                                -1.0
                            },
                        sine: false,
                        near: 0.0,
                    });
                }
            }
        }
        let touch = (p.slip.0 * 1.0e-3, p.slip.1 * 1.0e-3);
        let mut course = Course::new(Plan { rows, touch }, ear, false, rate);
        course.damper = (p.damper * (octave * 0.3).exp2() / rate) as f32;
        course.land = 0.12;
        course.sawari = (p.sawari.0 as f32, p.sawari.1 as f32);
        course.knock_with(p.knock, ear, rate);
        course.seed((seed as u32) ^ (u32::from(key) * 7919 + 1));
        course
    }
    pub fn strike(
        p: &Strike,
        base: u8,
        key: u8,
        ear: &Ear,
        zeros: &[(usize, f64)],
        seed: u64,
        rate: f64,
    ) -> Course {
        let octave = (f64::from(key) - f64::from(base)) / 12.0;
        let hz0 = 440.0 * ((f64::from(key) - 69.0) / 12.0).exp2();
        let slow = (octave * p.lean).exp2();
        let dice = |j: u64| 2.0 * chance(seed * 65_537 + u64::from(key) * 4096 + j) - 1.0;
        let closed = key < p.closed;
        let choke = if closed { 38.0 } else { 0.0 };
        let mut rows = Vec::new();
        let mut spread = false;
        let mut put = |hz: f64, gain: f64, times: f64, j: u64| {
            if hz > (0.44 * rate).min(16_000.0) || hz < 15.0 {
                return;
            }
            let f = hz / 1000.0;
            let uneven = (p.uneven * dice(j + 2000)).exp();
            let loss =
                (p.fade[0] + p.fade[1] * f + p.fade[2] * f * f) * slow * times * uneven + choke;
            let split = hz * ((p.split * (0.6 + 0.4 * dice(j)) / 1200.0).exp2() - 1.0);
            let sine = p.pickup == 0.0;
            if p.split > 0.0 {
                // 完全な対称ではないので、少しずれた 2 つに分かれる
                let share = 0.5 + 0.3 * dice(j + 1000);
                rows.push(Row {
                    hz: hz + split / 2.0,
                    loss,
                    gain: gain * share,
                    sine,
                    near: 0.0,
                });
                rows.push(Row {
                    hz: hz - split / 2.0,
                    loss: loss * 0.9,
                    gain: gain * (1.0 - share),
                    sine,
                    near: 0.0,
                });
            } else {
                rows.push(Row {
                    hz,
                    loss,
                    gain,
                    sine,
                    near: 0.0,
                });
            }
        };
        match p.shape {
            Shape::Bars(bars) => {
                for (j, &(ratio, strong, times)) in bars.iter().enumerate() {
                    // 高い鍵ほど、上の振動は弱い
                    put(hz0 * ratio, strong, times, j as u64);
                }
            }
            Shape::Skin { spot, load, air } => {
                for (j, &(m, zero)) in zeros.iter().enumerate() {
                    let plain = zero / 2.4048;
                    // まわりの空気の重さは、低い振動ほど高さを下げる
                    let heavy = |x: f64| x / (1.0 + load / x).sqrt();
                    let hz = hz0 * heavy(plain) / heavy(1.0) * (1.0 + 0.006 * dice(j as u64 + 50));
                    let strong = bessel(m, zero * spot).abs().max(0.02) / bessel(m + 1, zero).abs();
                    // 同心円の振動は音をよく出して早く消え、分かれる振動は弱く長い
                    let (send, times) = if m == 0 {
                        (1.0, 1.5)
                    } else {
                        (0.75 / (m as f64).sqrt(), 1.0)
                    };
                    put(hz, strong * send * 0.6, times, j as u64);
                }
                for (j, &(ratio, strong, times)) in air.iter().enumerate() {
                    put(hz0 * ratio, strong, times, 200 + j as u64);
                }
            }
            Shape::Plate {
                from,
                count,
                to,
                tone,
            } => {
                spread = true;
                let shift = octave.exp2();
                for j in 0..count {
                    let u = (j as f64 + 0.5 + 0.45 * dice(j as u64)) / count as f64;
                    // 薄い板の振動は、低いところから等間隔に並ぶ。上は間引いて、その分を強くする
                    let hz = from * (to / from).powf(u.powf(0.72));
                    let gap =
                        hz * (to / from).ln() * 0.72 * u.max(1.0e-3).powf(-0.28) / count as f64;
                    let gain = db(curve(tone, hz))
                        * (gap / 20.0).sqrt()
                        * (0.5 + 0.5 * dice(j as u64 + 5000).abs())
                        * dice(j as u64 + 9000).signum();
                    put(hz * shift, gain * 0.1, 1.0, j as u64);
                }
            }
        }
        let rows = std::mem::take(&mut rows);
        let short = (-octave * p.hard).exp2();
        let touch = (p.touch.0 * 1.0e-3 * short, p.touch.1 * 1.0e-3 * short);
        let mut course = Course::new(Plan { rows, touch }, ear, spread, rate);
        course.damper = if closed {
            0.0
        } else {
            (p.damper / rate) as f32
        };
        course.land = if spread { 0.8 } else { 0.6 };
        course.glide = p.glide as f32;
        course.closed = closed;
        course.knock_with(p.knock, ear, rate);
        if p.wires.0 > 0.0 {
            let (gain, hz, ms) = p.wires;
            course.wires_set = (
                (gain / ear.at(hz).max(1.0e-3) * 1.8) as f32,
                (1.0 - (-TAU * hz / rate).exp()) as f32,
                (-1000.0 / (ms * rate)).exp() as f32,
            );
        }
        if p.bloom.0 > 0.0 {
            course.grow_set = (p.bloom.0 as f32, (p.bloom.1 * 0.001 * rate) as f32);
        }
        if p.pickup != 0.0 {
            course.pickup = Pickup::Rod(p.pickup as f32, 0.55);
            course.rest();
        }
        course.seed((seed as u32) ^ (u32::from(key) * 7919 + 1));
        course
    }
    fn new(plan: Plan, ear: &Ear, spread: bool, rate: f64) -> Course {
        // 打ってから 0.15 秒の、耳に届く強さをそろえる
        let middle = plan.touch.0 + 0.6 * (plan.touch.1 - plan.touch.0);
        let parts: Vec<[f64; 2]> = plan
            .rows
            .iter()
            .map(|r| {
                let fade = 2.0 * r.loss * 0.15;
                let last = (1.0 - (-fade).exp()) / fade.max(1.0e-9);
                [r.hz, r.gain * soft(r.hz, middle) * last.sqrt()]
            })
            .collect();
        let heard = |ear_at: fn(&Ear, f64) -> f64, ratio: f64| {
            let one = |p: &[f64; 2]| (p[1] * ear_at(ear, p[0] * ratio)).powi(2);
            parts.iter().map(one).sum::<f64>().sqrt().max(1.0e-9)
        };
        let (loud, wide) = (heard(Ear::exact, 1.0), heard(Ear::at, 1.0));
        let whole: f64 = plan
            .rows
            .iter()
            .map(|r| (r.gain * soft(r.hz, middle)).powi(2))
            .sum::<f64>();
        Course {
            groups: Group::pack(&plan.rows, rate, spread),
            level: (1.0 / loud) as f32,
            lift: (wide / loud) as f32,
            even: (Even::new(|ratio| heard(Ear::exact, ratio)), 0.0),
            damper: 0.0,
            pace: (rate / 48_000.0) as f32,
            push: [Push::default(); 3],
            touch: (plan.touch.0 * rate, plan.touch.1 * rate),
            land: 0.6,
            fading: 0,
            fade: 1.0,
            glide: 0.0,
            heat: 0.0,
            whole: (whole as f32).max(1.0e-12),
            pickup: Pickup::None,
            last: 0.0,
            sawari: (0.0, 0.0),
            knock: [0.0; 4],
            knock_set: (0.0, 0.1, 0.9),
            wires: [0.0; 4],
            wires_set: (0.0, 0.1, 0.9),
            grow: [0.0; BANDS],
            grow_set: (0.0, 1.0),
            grown: [0.0; BANDS],
            growing: false,
            high: 0.0,
            seed: 1,
            slowest: plan.rows.iter().map(|r| r.loss).fold(f64::MAX, f64::min),
            dice: [1, 2, 3],
            place: 0.5,
            on: false,
            held: false,
            closed: false,
        }
    }
    fn knock_with(&mut self, knock: crate::set::Knock, ear: &Ear, rate: f64) {
        // フィルターで減る分を戻して、耳に届く大きさを gain にそろえる
        let w = 1.0 - (-TAU * knock.hz / rate).exp();
        let gain = knock.gain / ear.at(knock.hz).max(1.0e-3) * (6.0 / w).sqrt();
        self.knock_set = (
            gain as f32,
            w as f32,
            (-1000.0 / (knock.ms * rate)).exp() as f32,
        );
    }
    /// 打つ・弾く。force は 0〜1
    pub fn hit(&mut self, force: f32, rate: f32) {
        let v = force.max(0.02);
        let strong = v.powf(1.5); // 弱い音と強い音の差は、およそ 35 dB
        let soft = 1.0 - v.sqrt();
        let long = self.touch.1 as f32 + (self.touch.0 - self.touch.1) as f32 * soft * 1.6;
        let wait = if self.on {
            // 鳴っている弦や膜に触れて、いったん弱める
            let n = (0.002 * rate) as usize;
            self.fading = n;
            self.fade = self.land.powf(1.0 / n as f32);
            n
        } else {
            0
        };
        let size = strong;
        if let Some(free) = self.push.iter_mut().find(|p| p.size == 0.0) {
            *free = Push {
                at: 0.0,
                wait,
                length: long.max(1.0),
                size,
            };
        }
        self.knock[0] = self.knock_set.0 * strong * self.lift / self.level;
        self.wires[0] = self.wires[0].max(self.wires_set.0 * strong * self.lift / self.level);
        let grow = self.grow_set.0 * v * v * strong;
        for (b, g) in self.grow.iter_mut().enumerate() {
            *g += grow * (0.35 + 0.13 * b as f32);
        }
        self.growing = grow > 0.0;
        self.on = true;
        self.groups.iter_mut().for_each(|g| g.alive = true);
    }
    /// 雑音の並びも含めて、最初の状態に戻す
    pub fn reset(&mut self) {
        self.stop();
        self.seed(self.seed);
    }
    pub fn stop(&mut self) {
        self.groups.iter_mut().for_each(Group::quiet);
        self.push = [Push::default(); 3];
        (self.knock[0], self.knock[1], self.knock[2]) = (0.0, 0.0, 0.0);
        self.wires = [0.0; 4];
        (self.grow, self.grown, self.growing, self.high) = Default::default();
        self.even.1 = 0.0;
        (self.on, self.held, self.heat, self.fading) = (false, false, 0.0, 0);
        self.rest();
    }
    fn seed(&mut self, seed: u32) {
        self.seed = seed;
        self.dice = [seed, seed ^ 0x5bd1_e995, seed ^ 0x9e37_79b9];
    }
    fn noise(&mut self, who: usize) -> f32 {
        let dice = &mut self.dice[who];
        *dice = dice.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        *dice as i32 as f32 / 2_147_483_648.0
    }
    /// n は 32 まで。y は両方・左寄り・右寄り
    pub fn next(&mut self, n: usize, bend: f32, ring: f32, choke: f32, out: &mut [[f32; 32]; 3]) {
        let mut x = [0.0f32; 32];
        for x in &mut x[..n] {
            *x = self.push.iter_mut().map(Push::next).sum();
        }
        let mut y = [[0.0f32; 32]; 3];
        let high = bend + self.high;
        let ratio = if high == 0.0 {
            0.0
        } else {
            (high / 12.0).exp2() - 1.0
        };
        let m = self.fading.min(n);
        let extra = choke + if self.held { 0.0 } else { self.damper };
        let calm = (-extra).exp();
        if self.sawari.0 > 0.0 {
            self.touching(&x[..n], (ratio, ring, calm), m, &mut y);
        } else if self.growing {
            // 帯域ごとに、違う速さで育つ力を入れる
            let mut dice = [[0.0f32; BANDS]; 32];
            for one in dice[..n].iter_mut().flatten() {
                *one = self.noise(0);
            }
            for band in 0..BANDS {
                let mut z = x;
                let rise = self.grow_set.1 * (0.25 + 0.35 * band as f32);
                let (up, down) = (1.0 / rise, (-1.0 / (rise * 1.5)).exp());
                for (z, dice) in z[..n].iter_mut().zip(&dice) {
                    self.grown[band] += up * (self.grow[band] - self.grown[band]);
                    self.grow[band] *= down;
                    *z += dice[band] * self.grown[band] * 0.02 / self.pace.sqrt();
                }
                for group in self.groups.iter_mut().filter(|g| g.band == band) {
                    touched(
                        std::slice::from_mut(group),
                        &z[..n],
                        (ratio, ring, calm),
                        (m, self.fade),
                        &mut y,
                    );
                }
            }
        } else {
            touched(
                &mut self.groups,
                &x[..n],
                (ratio, ring, calm),
                (m, self.fade),
                &mut y,
            );
        }
        self.fading -= m;
        let slow = 1.0 - (-0.0015 / self.pace).exp(); // およそ 14 ms
        for i in 0..n {
            let sum = y[0][i] + y[1][i] + y[2][i];
            self.heat += slow * (sum * sum * 2.0 - self.heat);
        }
        if let Pickup::Rod(off, swing) = self.pickup {
            // 棒の先が磁石の前を通る。磁石の強さは距離で曲がるので、強く弾くほど倍音が増える
            let k = swing / self.whole.sqrt();
            for y in &mut y[0][..n] {
                let at = *y * k * 0.6 + off;
                let flux = 1.0 / (1.0 + at * at * 2.2);
                *y = (flux - self.last) / k * 1.5 * self.pace;
                self.last = flux;
            }
        }
        if self.wires[0] > 0.0 {
            let (_, w, keep) = self.wires_set;
            for i in 0..n {
                let noise = self.noise(1);
                // 膜が強く動いている間は鳴り続け、止まると早く消える
                self.wires[0] *= keep;
                let a = noise * self.wires[0];
                self.wires[1] += w * (a - self.wires[1]);
                let high = a - self.wires[1];
                self.wires[2] += 0.75 * (high - self.wires[2]);
                y[0][i] += self.wires[2];
            }
        }
        if self.knock[0] > 0.0 {
            let (_, w, keep) = self.knock_set;
            for y in &mut y[0][..n] {
                let a = self.noise(2) * self.knock[0];
                self.knock[0] *= keep;
                // 低い所を抜いた、ひと山の雑音
                self.knock[1] += w * (a - self.knock[1]);
                self.knock[2] += 0.2 * w * (self.knock[1] - self.knock[2]);
                *y += self.knock[1] - self.knock[2];
            }
        }
        let (goal, rate) = (self.even.0.at(bend), 48_000.0 * self.pace);
        for i in 0..n {
            let level = self.level * Even::follow(&mut self.even.1, goal, rate);
            for (out, y) in out.iter_mut().zip(&y) {
                out[i] += y[i] * level;
            }
        }
    }
    /// 弦が駒の広い面に触れる。触れた力が、そのまま弦に戻る
    fn touching(
        &mut self,
        x: &[f32],
        (ratio, ring, calm): (f32, f32, f32),
        m: usize,
        y: &mut [[f32; 32]; 3],
    ) {
        let (hard, gap) = self.sawari;
        for (i, &x) in x.iter().enumerate() {
            let mut near = 0.0;
            for group in &self.groups {
                for k in 0..LANES {
                    near += group.now[1][k] * group.near[k];
                }
            }
            let over = (near - gap).max(0.0);
            let push = hard * over / (1.0 + hard * over * 0.5);
            let fade = calm * if i < m { self.fade } else { 1.0 };
            for group in &mut self.groups {
                for k in 0..LANES {
                    group.now[0][k] -= push * group.near[k] * 20.0 / self.pace;
                }
            }
            let mut one = [[0.0f32; 32]; 3];
            run(&mut self.groups, &[x], (ratio, ring, fade), &mut one);
            y[0][i] = one[0][0];
        }
    }
    /// 32 サンプルごとに呼ぶ。強く揺れている間は、張りが増えて高さが上がる
    pub fn tune(&mut self) {
        let heat = (self.heat / self.whole).min(4.0);
        self.high = self.glide * heat.sqrt().min(1.2);
    }
    /// 512 サンプルごとに呼ぶ。雑音の乱数を止めるのも、ここだけ
    pub fn check(&mut self, quiet: f32) {
        if self.wires[0] * self.level < 1.0e-6 {
            self.wires = [0.0; 4];
        }
        if self.knock[0] * self.level < 1.0e-7 {
            (self.knock[0], self.knock[1], self.knock[2]) = (0.0, 0.0, 0.0);
        }
        self.growing &= self.grow.iter().chain(&self.grown).any(|g| *g > 1.0e-7);
        let busy = self.push.iter().any(|p| p.size != 0.0)
            || self.knock[0] > 0.0
            || self.wires[0] > 0.0
            || self.growing;
        if self.on && !busy && !sweep(&mut self.groups, quiet / self.level) {
            self.on = false;
            self.heat = 0.0;
        }
        if !self.on {
            self.rest();
        }
    }
    /// 棒が止まっているときの、磁石の強さから始める
    fn rest(&mut self) {
        if let Pickup::Rod(off, _) = self.pickup {
            self.last = 1.0 / (1.0 + off * off * 2.2);
        }
    }
}

/// つられて鳴る弦の束
pub fn open(keys: &[u8], rate: f64) -> Vec<Group> {
    let mut rows = Vec::new();
    for &key in keys {
        let hz0 = 440.0 * ((f64::from(key) - 69.0) / 12.0).exp2();
        for n in 1..=8 {
            let hz = hz0 * f64::from(n);
            let loss = 1.2 + hz / 1000.0;
            rows.push(Row {
                hz,
                loss,
                gain: 2.0 * loss / rate,
                sine: false,
                near: 0.0,
            });
        }
    }
    let mut groups = Group::pack(&rows, rate, false);
    groups.iter_mut().for_each(|g| g.alive = true);
    groups
}
pub fn hush(groups: &mut [Group]) {
    groups.iter_mut().for_each(|g| g.now = Default::default());
}
